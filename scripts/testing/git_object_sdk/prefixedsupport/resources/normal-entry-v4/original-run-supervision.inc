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
    kill -TERM "$stage_pid" 2>/dev/null || true
    wait "$stage_pid"
    cleanup_result=$?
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
    shasum -a 256 Cargo.lock > "$out/Cargo.lock.after.sha256"; freeze_lock_result=$?
    freeze_after_complete=1
    printf 'snapshot_exit=%s\ncompare_exit=%s\nframe_compare_exit=%s\noutput_compare_exit=%s\nlock_hash_exit=%s\n' "$freeze_snapshot_result" "$freeze_assert_result" "$frame_assert_result" "$output_assert_result" "$freeze_lock_result" > "$out/exit-freeze-summary.txt" || exiting=4
    if [[ $freeze_snapshot_result -ne 0 || $freeze_assert_result -ne 0 || $frame_assert_result -ne 0 || $output_assert_result -ne 0 || $freeze_lock_result -ne 0 ]]; then
      [[ $exiting -ne 0 ]] || exiting=4
    fi
  fi
  [[ $interrupted -eq 0 ]] || exiting=130
  exit "$exiting"
}
trap 'cleanup_exit "$?"' EXIT
trap 'interrupted=1; printf "signal=INT\n" >> "$out/signals.log" 2>/dev/null || true; if [[ -n $stage_pid ]]; then kill -INT "$stage_pid" 2>/dev/null || true; fi' INT
trap 'interrupted=1; printf "signal=TERM\n" >> "$out/signals.log" 2>/dev/null || true; if [[ -n $stage_pid ]]; then kill -TERM "$stage_pid" 2>/dev/null || true; fi' TERM

set -e
rust_processes > "$out/rust-processes-preflight.txt"
foreign_rust_processes > "$out/krr-processes-preflight.txt" || fail 'cannot establish KRR process ownership at preflight'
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

gate_result=0
stop_reason=
sample_no=0
if [[ $interrupted -ne 0 ]]; then
  gate_result=130
  stop_reason=signal-before-stage
else
  budget=$(remaining 1 prestart-budget) || { stop_reason='deadline-or-budget-failed'; gate_result=4; }
fi
if [[ -z $stop_reason ]]; then
  if ! json_sample prestart prestart "$budget"; then stop_reason=measurement-failed; gate_result=4
  else
    read -r target_kib free_kib _sample_identity < "$out/samples/prestart.values.txt"
    if (( free_kib < 12582912 )); then stop_reason=free-space-below-12GiB; gate_result=3
    elif (( target_kib > target_limit )); then stop_reason='target-exceeded-6GiB'; gate_result=3
    fi
  fi
fi
if [[ -z $stop_reason && $interrupted -ne 0 ]]; then stop_reason=signal-before-stage; gate_result=130; fi
if [[ -z $stop_reason ]]; then
  budget=$(remaining 600 stage-budget) || { stop_reason='deadline-or-budget-failed'; gate_result=4; }
fi
if [[ -z $stop_reason && $interrupted -ne 0 ]]; then stop_reason=signal-before-stage; gate_result=130; fi
if [[ -z $stop_reason ]]; then
  set +e
  gtimeout --kill-after=10s "${budget}s" bash "$stage" > "$out/execution.log" 2>&1 &
  stage_pid=$!
  stage_group=$stage_pid
  set -e
  stage_result=0
  while kill -0 "$stage_pid" 2>/dev/null; do
    if ! foreign_rust_processes > "$out/foreign-rust-latest.txt"; then
      stop_reason=foreign-rust-observation-failed
      break
    elif [[ -s "$out/foreign-rust-latest.txt" ]]; then
      stop_reason=yield-to-KRR-rust-build
      break
    fi
    # 全stageの期限はGNU timeout、各sampleの期限はhelper内のmonotonic検査で維持する。
    budget=1
    sample_no=$((sample_no + 1))
    id="loop-$sample_no"
    if ! json_sample monitor "$id" "$budget"; then stop_reason=measurement-failed; break; fi
    read -r target_kib free_kib _sample_identity < "$out/samples/$id.values.txt"
    if (( free_kib < 12582912 )); then stop_reason=free-space-below-12GiB
    elif (( target_kib > target_limit )); then stop_reason='target-exceeded-6GiB'
    fi
    [[ -z $stop_reason ]] || break
    [[ $interrupted -eq 0 ]] || { stop_reason=signal; break; }
    sleep 1
  done
  if [[ -n $stop_reason || $interrupted -ne 0 ]]; then
    [[ -z $stop_reason ]] || printf '%s\n' "$stop_reason" > "$out/resource-stop.txt"
    kill -TERM "$stage_pid" 2>/dev/null || true
  fi
  set +e
  wait "$stage_pid"
  stage_result=$?
  if [[ $interrupted -ne 0 ]]; then
    cleanup_exit 130
  fi
  gate_result=$stage_result
  stage_pid=
  set -e
  [[ -z $stop_reason ]] || gate_result=4
  [[ $interrupted -eq 0 ]] || { gate_result=130; stop_reason=signal; }
  printf '%s\n' "$stage_result" > "$out/stage-exit.txt"
else
  stage_result=$gate_result
fi
date -u '+%Y-%m-%dT%H:%M:%SZ' > "$out/finished-at.txt"
printf '%s\n' "$(( $(date +%s) - start_epoch ))" > "$out/elapsed-seconds.txt"
[[ -z $stop_reason ]] || printf '%s\n' "$stop_reason" > "$out/resource-stop.txt"
printf '%s\n' "$gate_result" > "$out/exit.txt"

set +e
budget=$(remaining 1 final-budget); budget_result=$?
final_id=final
if [[ $budget_result -eq 0 ]]; then json_sample final "$final_id" "$budget"; final_sample_result=$?; else final_sample_result=1; fi
if [[ $final_sample_result -eq 0 ]]; then
  read -r final_target final_free _sample_identity < "$out/samples/$final_id.values.txt"
else
  final_target=''
  final_free=''
fi
snapshot after; snapshot_result=$?
assert_snapshot after; assert_result=$?
python3 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"; frame_result=$?
python3 -I -S -B "$guard" verify-output --frame "$frame" --repo "$root" --output-seal "$out/generated-output-seal.json"; output_result=$?
shasum -a 256 Cargo.lock > "$out/Cargo.lock.after.sha256"; lock_hash_result=$?
freeze_after_complete=1
rust_processes > "$out/remaining-rust-processes.txt"; rust_result=$?
ps -axo pid=,pgid=,ucomm=,args= | awk -v pgid="${stage_group:-none}" '$2 == pgid {print}' > "$out/remaining-stage-group.txt"; group_result=$?
summary_result=0
{
  printf 'gate_exit=%s\nsnapshot_exit=%s\nsnapshot_compare_exit=%s\nframe_compare_exit=%s\noutput_compare_exit=%s\nlock_after_hash_exit=%s\nfinal_sample_exit=%s\nrust_scan_exit=%s\ngroup_scan_exit=%s\n' "$gate_result" "$snapshot_result" "$assert_result" "$frame_result" "$output_result" "$lock_hash_result" "$final_sample_result" "$rust_result" "$group_result" || summary_result=1
  printf 'scope_note=Only narrow cargo/rustc/rustdoc process-name and recorded stage-group observations; no global descendant absence claim\n' || summary_result=1
  printf 'unrelated_rust_policy=Observed separately; only owned stage-group absence is a postflight requirement\n' || summary_result=1
} > "$out/postflight-summary.txt" || summary_result=1
postflight=0
[[ $snapshot_result -eq 0 && $assert_result -eq 0 && $frame_result -eq 0 && $output_result -eq 0 && $lock_hash_result -eq 0 && $final_sample_result -eq 0 && $rust_result -eq 0 && $group_result -eq 0 && $summary_result -eq 0 ]] || postflight=1
[[ ! -s "$out/remaining-stage-group.txt" ]] || postflight=1
[[ $final_target =~ ^[0-9]+$ && $final_target -le $target_limit ]] || postflight=1
[[ $final_free =~ ^[0-9]+$ && $final_free -ge 12582912 ]] || postflight=1
if [[ $interrupted -ne 0 ]]; then
  postflight=1
  gate_result=130
fi
