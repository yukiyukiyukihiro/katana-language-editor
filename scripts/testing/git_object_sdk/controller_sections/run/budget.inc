json_sample() {
  local kind=$1 id=$2 duration=$3 initial=${4:-false} rc=0
  local base="$out/samples/$id"
  local -a args=("$helper" sample --deadline "$deadline" --output-dir "$out/samples" --sample-id "$id")
  if [[ $initial == true ]]; then
    args+=(--initial)
  else
    [[ $target_identity =~ ^[0-9]{1,19}:[0-9]{1,19}$ ]] || return 1
    args+=(--expected-identity "$target_identity")
  fi
  LC_ALL=C gtimeout --kill-after=0.1s "${duration}s" bash "$phase_launcher" "$base.phase" "${args[@]}" > "$base.stdout" 2> "$base.stderr" || rc=$?
  : "${rc:=0}"
  printf '%s\n' "$rc" > "$base.exit.txt" || return 1
  printf '%s\n' "$kind" > "$base.kind.txt" || return 1
  [[ $rc -eq 0 ]] || return 1
  SAMPLE_STDOUT="$base.stdout" SAMPLE_ID="$id" SAMPLE_INITIAL="$initial" SAMPLE_EXPECTED_IDENTITY="$target_identity" python3 -I -S -B -c 'import json,os,re,sys; d=json.load(open(os.environ["SAMPLE_STDOUT"],encoding="utf-8")); m=sys.maxsize; t=d.get("target_identity") if isinstance(d,dict) else None; identity_ok=isinstance(t,str) and (t=="absent" or (re.fullmatch(r"(0|[1-9][0-9]{0,18}):(0|[1-9][0-9]{0,18})",t) is not None and all(int(v)<=m for v in t.split(":")))); valid=isinstance(d,dict) and d.get("sample_id")==os.environ["SAMPLE_ID"] and all(type(d.get(k)) is int and 0 <= d[k] <= m for k in ("target_kib","free_kib")) and identity_ok and (t!="absent" or d["target_kib"]==0) and (os.environ["SAMPLE_INITIAL"]=="true" or t==os.environ["SAMPLE_EXPECTED_IDENTITY"]);
if not valid: raise SystemExit(1)
print(d["target_kib"],d["free_kib"],t)' > "$base.values.txt" 2> "$base.parse.stderr" || return 1
}

remaining() {
  local maximum=$1 label=$2 rc=0
  gtimeout --kill-after=0.1s 1s bash "$phase_launcher" "$out/$label.phase" "$helper" remaining --deadline "$deadline" --maximum "$maximum" > "$out/$label.stdout" 2> "$out/$label.stderr" || rc=$?
  : "${rc:=0}"
  printf '%s\n' "$rc" > "$out/$label.exit.txt" || return 1
  [[ $rc -eq 0 ]] || return 1
  local value
  IFS= read -r value < "$out/$label.stdout" || return 1
  [[ $value =~ ^[0-9]+([.][0-9]+)?$ ]] || return 1
  awk -v n="$value" 'BEGIN {exit !(n > 0)}' || return 1
  printf '%s\n' "$value"
}

stage_pid=''
stage_group=''
interrupted=0
freeze_before_complete=0
freeze_after_complete=0
cleanup_exit() {
  local exiting=$1 cleanup_result=0 freeze_snapshot_result freeze_assert_result freeze_lock_result
  trap - EXIT
  set +e
  if [[ -n $stage_pid ]]; then
    # GNU timeoutの10秒kill graceを保ち、再通知でwaitを中断させない。
    trap '' INT TERM
    python3 -I -S -B "$guard" stop-owned --frame "$frame" --repo "$root" || exiting=4
    wait "$stage_pid"
    cleanup_result=$?
    python3 -I -S -B "$guard" postflight-owned --frame "$frame" --repo "$root"
    [[ $? -eq 0 ]] || exiting=4
    stage_pid=''
    [[ $exiting -ne 0 ]] || exiting=4
    printf 'owned_stage_reaped=%s\n' "$cleanup_result" > "$out/exit-cleanup.txt" || exiting=4
  fi
  trap 'exit 130' INT TERM
  if [[ $freeze_before_complete -eq 1 && $freeze_after_complete -eq 0 ]]; then
    # helper 失敗や中断でも最後の呼出し後を照合し、通常 postflight との重複を避ける。
    snapshot after; freeze_snapshot_result=$?
    assert_snapshot after; freeze_assert_result=$?
    python3 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"; frame_assert_result=$?
    if [[ -f "$out/generated-output-seal.json" && ! -L "$out/generated-output-seal.json" ]]; then
      python3 -I -S -B "$guard" verify-output --frame "$frame" --repo "$root" --output-seal "$out/generated-output-seal.json"
      output_assert_result=$?
    else
      output_assert_result=1
    fi
    python3 -I -S -B "$guard" verify-acceptance --frame "$frame" --repo "$root"
    acceptance_assert_result=$?
    [[ $acceptance_assert_result -eq 0 ]] || exiting=4
    shasum -a 256 Cargo.lock > "$out/Cargo.lock.after.sha256"; freeze_lock_result=$?
    freeze_after_complete=1
    printf 'snapshot_exit=%s\ncompare_exit=%s\nframe_compare_exit=%s\noutput_compare_exit=%s\nlock_hash_exit=%s\nacceptance_compare_exit=%s\n' "$freeze_snapshot_result" "$freeze_assert_result" "$frame_assert_result" "$output_assert_result" "$freeze_lock_result" "$acceptance_assert_result" > "$out/exit-freeze-summary.txt" || exiting=4
    if [[ $freeze_snapshot_result -ne 0 || $freeze_assert_result -ne 0 || $frame_assert_result -ne 0 || $output_assert_result -ne 0 || $freeze_lock_result -ne 0 ]]; then
      [[ $exiting -ne 0 ]] || exiting=4
    fi
  fi
  [[ $interrupted -eq 0 ]] || exiting=130
  exit "$exiting"
}
trap 'cleanup_exit "$?"' EXIT
trap 'interrupted=1; printf "signal=INT\n" >> "$out/signals.log" 2>/dev/null || true; if [[ -n $stage_pid ]]; then python3 -I -S -B "$guard" interrupt-owned --frame "$frame" --repo "$root" || true; fi' INT
trap 'interrupted=1; printf "signal=TERM\n" >> "$out/signals.log" 2>/dev/null || true; if [[ -n $stage_pid ]]; then python3 -I -S -B "$guard" stop-owned --frame "$frame" --repo "$root" || true; fi' TERM

set -e
rust_processes > "$out/rust-processes-preflight.txt"
observe_foreign > "$out/krr-processes-preflight.txt" || fail 'cannot establish KRR process ownership at preflight'
[[ ! -s "$out/krr-processes-preflight.txt" ]] || fail 'KRR Rust build present at preflight'
cmp Cargo.lock "$frame/after.toml" || fail 'root Cargo.lock differs from sealed after lock'
snapshot before || fail 'prepared source/runner freeze verification failed before helper execution'
python3 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json" || fail 'fresh source/controller freeze changed before stages'
freeze_before_complete=1
set +e
gtimeout --kill-after=0.1s 1s bash "$phase_launcher" "$out/deadline.phase" "$helper" deadline --seconds 600 > "$out/deadline.stdout" 2> "$out/deadline.stderr"
deadline_result=$?
set -e
printf '%s\n' "$deadline_result" > "$out/deadline.exit.txt"
[[ $deadline_result -eq 0 ]] || fail 'deadline creation failed'
IFS= read -r deadline < "$out/deadline.stdout"
[[ $deadline =~ ^[0-9]+([.][0-9]+)?$ ]] || fail 'invalid deadline token'
budget=$(remaining 1 initial-sample-budget) || fail 'initial sample budget failed'
json_sample initial initial "$budget" true || fail 'initial sample failed'
read -r initial_target initial_free initial_identity < "$out/samples/initial.values.txt"
readonly initial_identity
[[ $initial_free -ge 12582912 ]] || fail 'initial free space below 12 GiB'
target_limit=$((initial_target + 6291456))
budget=$(remaining 1 target-init-budget) || fail 'target initialization budget failed'
init_result=0
gtimeout --kill-after=0.1s "${budget}s" bash "$phase_launcher" "$out/target-init.phase" "$helper" target-init --deadline "$deadline" --initial-identity "$initial_identity" > "$out/target-initialization.txt" 2> "$out/target-init.stderr" || init_result=$?
printf '%s\n' "$init_result" > "$out/target-init.exit.txt"
[[ $init_result -eq 0 ]] || fail 'private target initialization failed'
target_identity=$(< "$out/target-initialization.txt")
[[ $target_identity =~ ^[0-9]{1,19}:[0-9]{1,19}$ ]] || fail 'invalid initialized target identity'
[[ $initial_identity == absent || $target_identity == "$initial_identity" ]] || fail 'initialized target identity does not match initial sample'
readonly target_identity
date -u '+%Y-%m-%dT%H:%M:%SZ' > "$out/started-at.txt"
start_epoch=$(date +%s)
export KLE_GATE_OUTPUT="$out" KLE_METADATA_OUTPUT="$out"
