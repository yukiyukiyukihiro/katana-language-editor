#!/usr/bin/env bash
set -uo pipefail
[[ $# -eq 0 ]] || exit 2

root=/Users/hiroyuki_furuno/works/private/katana-language-editor
out="$root/tmp/acceptance/dependency-owned-resolver-attempt-01"
frame="$out/frame"
guard="$frame/controller/resolver_guard.py"
helper="$frame/controller/measure.py"
freeze_helper="$frame/controller/source_freeze.py"
phase_launcher="$frame/controller/phase.sh"
stage="$frame/controller/resolver_stages.sh"
freeze="$out/source.sha256"
readonly target="$root/tmp/acceptance/kle-owned-runtime-build-20261022"
target_identity=''
registry_identity=''
cd "$root"

fail() { printf '%s\n' "$*" >&2; exit 2; }
[[ ${KLE_NONCOMPETING_RUN:-} == 1 ]] || fail 'explicit KLE_NONCOMPETING_RUN=1 is required'
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" check-priority || fail 'self niceness must be known and at least 19'
[[ -d "$out" && ! -L "$out" && -f "$out/prepare.complete" && -f "$frame/resolver-freeze.json" && -f "$freeze" && ! -e "$out/samples" && ! -L "$out/samples" && ! -e "$out/started-at.txt" ]] || fail "output directory is not freshly prepared: $out"
[[ ! -e "$out/resource-receipts" && ! -L "$out/resource-receipts" && ! -e "$out/watcher-context.json" && ! -L "$out/watcher-context.json" ]] || fail 'resource receipt/nonce state is already consumed'
[[ ! -L "$target" ]] || fail 'private target must not be a symlink'
if ! command -v gtimeout >/dev/null || ! command -v python3 >/dev/null || ! command -v lsof >/dev/null; then fail 'gtimeout, python3 and lsof are required'; fi
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" snapshot --frame "$frame" --repo "$root" --output "$out/fresh-start.json" || fail 'fresh source/controller freeze failed at start'
mkdir "$out/samples" || fail 'cannot exclusively create measurement output directory'
mkdir "$out/foreign-raw" || fail 'cannot exclusively create foreign observation output directory'

snapshot() (
  local suffix=$1 records="$out/git-state-$1.nul" path
  git ls-files --cached --others --exclude-standard -z > "$out/git-paths-$suffix.raw.nul" || exit
  while IFS= read -r -d '' path; do [[ $path == Cargo.lock ]] || printf '%s\0' "$path"; done < "$out/git-paths-$suffix.raw.nul" > "$out/git-paths-$suffix.nul" || exit
  LC_ALL=C sort -zu "$out/git-paths-$suffix.nul" > "$out/git-paths-sorted-$suffix.nul" || exit
  git ls-files --deleted -z > "$out/deleted-paths-$suffix.raw.nul" || exit
  while IFS= read -r -d '' path; do [[ $path == Cargo.lock ]] || printf '%s\0' "$path"; done < "$out/deleted-paths-$suffix.raw.nul" > "$out/deleted-paths-$suffix.nul" || exit
  LC_ALL=C sort -zu "$out/deleted-paths-$suffix.nul" > "$out/deleted-paths-sorted-$suffix.nul" || exit
  /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$freeze_helper" snapshot "$out/git-paths-sorted-$suffix.nul" "$out/deleted-paths-sorted-$suffix.nul" "$records" || exit
  shasum -a 256 "$0" "$frame/controller/resolver_launch.sh" "$frame/controller/resolver_prepare.sh" "$helper" "$freeze_helper" "$phase_launcher" "$stage" "$guard" "$frame/controller/owned_control.py" "$frame/controller/anchor.sh" > "$out/runner-$suffix.sha256" || exit
  shasum -a 256 "$freeze" > "$out/freeze-list-$suffix.sha256" || exit
  shasum -a 256 -c "$freeze" > "$out/source-freeze-$suffix.log"
)

assert_snapshot() {
  local suffix=$1
  cmp "$out/git-state-before.nul" "$out/git-state-$suffix.nul" &&
    cmp "$out/runner-before.sha256" "$out/runner-$suffix.sha256" &&
    cmp "$out/freeze-list-before.sha256" "$out/freeze-list-$suffix.sha256" &&
    cmp "$out/source-freeze-before.log" "$out/source-freeze-$suffix.log"
}

rust_processes() { ps -axo pid=,ucomm=,args= | awk '$2 ~ /^(cargo|rustc|rustdoc)$/ {print}'; }
record_foreign_observation() {
  printf 'pid=%s classification=%s detail=%s\n' "$1" "$2" "$3" >> "$out/foreign-observation-classification.log"
}

foreign_rust_processes() {
  local rows pid group name arguments cwd row cwd_path pid_records cwd_records file_records malformed cwd_result
  rows=$(ps -axo pid=,pgid=,ucomm=,args= | tee "$out/foreign-ps-latest.raw" |
    awk -v owned="$stage_group" '$3 ~ /^(cargo|rustc|rustdoc)$/ && $2 != owned {print}') || {
      record_foreign_observation unknown unknown process-list-failed
      return 1
    }
  [[ -n $rows ]] || return 0
  while read -r pid group name arguments; do
    if [[ $name == cargo ]]; then
      case "$arguments" in
        */cargo\ metadata|*/cargo\ metadata\ *|*/cargo\ fmt|*/cargo\ fmt\ *) continue ;;
      esac
    fi
    case "$arguments" in
      *'/katana-render-runtime/'*)
        record_foreign_observation "$pid" KRR-positive argv-path || return 1
        printf '%s %s %s %s\n' "$pid" "$group" "$name" "$arguments"
        continue ;;
    esac
    [[ $pid =~ ^[0-9]+$ ]] || return 1
    local native_base="$foreign_call_dir/$pid"
    if gtimeout --kill-after=0.1s 0.5s lsof -a -p "$pid" -d cwd -Fn > "$native_base.stdout.raw" 2> "$native_base.stderr.raw"; then
      cwd_result=0
    else
      cwd_result=$?
    fi
    printf '{"argv":["gtimeout","--kill-after=0.1s","0.5s","lsof","-a","-p","%s","-d","cwd","-Fn"],"exit_code":%s}\n' "$pid" "$cwd_result" > "$native_base.process.json" || return 1
    printf '%s\n' "$(< "$native_base.stderr.raw")" >> "$out/krr-observation.stderr" || return 1
    cwd=$(< "$native_base.stdout.raw")
    if [[ $cwd_result -eq 0 ]]; then
      cwd_path=''
      pid_records=0
      cwd_records=0
      file_records=0
      malformed=0
      while IFS= read -r row; do
        if [[ $row == *[[:cntrl:]]* ]]; then malformed=1; continue; fi
        case "$row" in
          "p$pid") pid_records=$((pid_records + 1)) ;;
          fcwd) file_records=$((file_records + 1)) ;;
          n/*) cwd_records=$((cwd_records + 1)); cwd_path=${row#n} ;;
          *) malformed=1 ;;
        esac
      done <<< "$cwd"
      if [[ $pid_records -ne 1 || $file_records -ne 1 || $cwd_records -ne 1 || $malformed -ne 0 || ! -d "$cwd_path" ]]; then
        record_foreign_observation "$pid" unknown empty-or-invalid-cwd || return 1
        return 1
      fi
      case "$cwd_path" in
        */katana-render-runtime|*/katana-render-runtime/*)
          record_foreign_observation "$pid" KRR-positive cwd-path || return 1
          printf '%s %s %s n%s\n' "$pid" "$group" "$name" "$cwd_path" ;;
        *)
          record_foreign_observation "$pid" known-non-KRR valid-cwd || return 1 ;;
      esac
    else
      # kill -0 の失敗を PID 消滅と解釈せず、権限不明も含めて観測失敗にする。
      record_foreign_observation "$pid" unknown "cwd-exit-$cwd_result-liveness-unproven" || return 1
      return 1
    fi
  done <<< "$rows"
}
foreign_sequence=0
observe_foreign() {
  local result=0
  foreign_sequence=$((foreign_sequence + 1))
  local foreign_call_dir="$out/foreign-raw/observation-$foreign_sequence"
  mkdir "$foreign_call_dir" || return 1
  printf '%s\n' "$foreign_call_dir" > "$out/foreign-current-dir.txt" || return 1
  /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B -c 'import time; print(time.monotonic_ns())' > "$out/foreign-started-ns.txt" || return 1
  foreign_rust_processes || result=$?
  /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B -c 'import time; print(time.monotonic_ns())' > "$out/foreign-finished-ns.txt" || return 1
  printf '%s\n' "$result" > "$out/foreign-exit.txt" || return 1
  return "$result"
}
json_sample() {
  local kind=$1 id=$2 duration=$3 initial=${4:-false} rc=0
  local base="$out/samples/$id"
  local -a args=("$helper" resolver-sample --deadline "$deadline" --output-dir "$out/samples" --sample-id "$id")
  if [[ $initial == true ]]; then
    args+=(--initial)
  else
    [[ $target_identity =~ ^[0-9]{1,19}:[0-9]{1,19}$ ]] || return 1
    args+=(--expected-identity "$target_identity" --expected-registry-identity "$registry_identity")
  fi
  LC_ALL=C gtimeout --kill-after=0.1s "${duration}s" bash "$phase_launcher" "$base.phase" "${args[@]}" > "$base.stdout" 2> "$base.stderr" || rc=$?
  : "${rc:=0}"
  printf '%s\n' "$rc" > "$base.exit.txt" || return 1
  printf '%s\n' "$kind" > "$base.kind.txt" || return 1
  [[ $rc -eq 0 ]] || return 1
  /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" sample-values --sample-id "$id" > "$base.values.txt" 2> "$base.parse.stderr" || return 1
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
    /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" stop-owned --frame "$frame" --repo "$root" || exiting=4
    wait "$stage_pid"
    cleanup_result=$?
    /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" postflight-owned --frame "$frame" --repo "$root"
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
    /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"; frame_assert_result=$?
    if [[ -f "$frame/updated-lock.json" && ! -L "$frame/updated-lock.json" ]]; then
      /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"
      output_assert_result=$?
    else
      output_assert_result=1
    fi
    /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"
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
  if [[ $exiting -ne 0 ]]; then
    printf '%s\n' "$exiting" > "$out/shell-cleanup-failed.txt" || exiting=4
    /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" partial || exiting=4
    if [[ ! -e "$out/resolver-postflight.json" ]]; then
      /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" postflight || exiting=4
    fi
  else
    # 成功receiptは終了処理の成功分岐だけで発行し、失敗収集から昇格させない。
    /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" postflight || exiting=4
  fi
  exit "$exiting"
}
trap 'cleanup_exit "$?"' EXIT
trap 'interrupted=1; printf "signal=INT\n" >> "$out/signals.log" 2>/dev/null || true; if [[ -n $stage_pid ]]; then /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" interrupt-owned --frame "$frame" --repo "$root" || true; fi' INT
trap 'interrupted=1; printf "signal=TERM\n" >> "$out/signals.log" 2>/dev/null || true; if [[ -n $stage_pid ]]; then /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" stop-owned --frame "$frame" --repo "$root" || true; fi' TERM

set -e
rust_processes > "$out/rust-processes-preflight.txt"
observe_foreign > "$out/krr-processes-preflight.txt" || fail 'cannot establish KRR process ownership at preflight'
[[ ! -s "$out/krr-processes-preflight.txt" ]] || fail 'KRR Rust build present at preflight'
cmp Cargo.lock "$frame/before.lock" || fail 'root Cargo.lock differs from sealed after lock'
snapshot before || fail 'prepared source/runner freeze verification failed before helper execution'
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json" || fail 'fresh source/controller freeze changed before stages'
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
read -r initial_target initial_free initial_identity initial_registry initial_registry_identity < "$out/samples/initial.values.txt"
readonly initial_identity
[[ $initial_free -ge 12582912 ]] || fail 'initial free space below 12 GiB'
target_limit=$((initial_target + 6291456))
budget=$(remaining 1 target-init-budget) || fail 'target initialization budget failed'
init_result=0
gtimeout --kill-after=0.1s "${budget}s" bash "$phase_launcher" "$out/target-init.phase" "$helper" resolver-init --deadline "$deadline" --initial-identity "$initial_identity" --initial-registry-identity "$initial_registry_identity" > "$out/target-initialization.txt" 2> "$out/target-init.stderr" || init_result=$?
printf '%s\n' "$init_result" > "$out/target-init.exit.txt"
[[ $init_result -eq 0 ]] || fail 'private target initialization failed'
read -r target_identity registry_identity < "$out/target-initialization.txt"
[[ $target_identity =~ ^[0-9]{1,19}:[0-9]{1,19}$ ]] || fail 'invalid initialized target identity'
[[ $initial_identity == absent || $target_identity == "$initial_identity" ]] || fail 'initialized target identity does not match initial sample'
readonly target_identity registry_identity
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
    read -r target_kib free_kib _sample_identity registry_kib _registry_identity < "$out/samples/prestart.values.txt"
    if (( free_kib < 12582912 )); then stop_reason=free-space-below-12GiB; gate_result=3
    elif (( target_kib > target_limit || (target_kib > initial_target ? target_kib - initial_target : 0) + (registry_kib > initial_registry ? registry_kib - initial_registry : 0) > 6291456 )); then stop_reason='target-exceeded-6GiB'; gate_result=3
    fi
  fi
fi
if [[ -z $stop_reason && $interrupted -ne 0 ]]; then stop_reason=signal-before-stage; gate_result=130; fi
if [[ -z $stop_reason ]]; then
  if ! /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" consume-run --frame "$frame" --repo "$root"; then
    stop_reason=run-consumption-failed
    gate_result=4
  fi
fi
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
  printf '{"watcher_pid":%s,"timeout_pid":%s,"sample_id":"prestart"}\n' "$$" "$stage_pid" > "$out/watcher-context.json" || stop_reason=watcher-context-write-failed
  if ! /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" bootstrap-owned --frame "$frame" --repo "$root" --timeout-pid "$stage_pid"; then
    stop_reason=owned-bootstrap-unverified-pending
  elif ! observe_foreign > "$out/foreign-rust-latest.txt"; then
    stop_reason=foreign-rust-observation-failed
  elif [[ -s "$out/foreign-rust-latest.txt" ]]; then
    stop_reason=yield-to-KRR-rust-build
  elif ! /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" publish-resource --frame "$frame" --repo "$root"; then
    stop_reason=resource-receipt-bootstrap-failed
  fi
  while kill -0 "$stage_pid" 2>/dev/null; do
    [[ -z $stop_reason ]] || break
    if [[ -e "$out/resolver-capture-stop-request.json" || -L "$out/resolver-capture-stop-request.json" ]]; then
      stop_reason=resolver-capture-exception
      break
    fi
    if [[ -e "$out/owned-completion.json" || -L "$out/owned-completion.json" ]]; then
      if /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" ack-owned --frame "$frame" --repo "$root"; then
        break
      else
        stop_reason=stage-completion-failed-or-group-residual
        break
      fi
    fi
    if ! observe_foreign > "$out/foreign-rust-latest.txt"; then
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
    read -r target_kib free_kib _sample_identity registry_kib _registry_identity < "$out/samples/$id.values.txt"
    if (( free_kib < 12582912 )); then stop_reason=free-space-below-12GiB
    elif (( target_kib > target_limit || (target_kib > initial_target ? target_kib - initial_target : 0) + (registry_kib > initial_registry ? registry_kib - initial_registry : 0) > 6291456 )); then stop_reason='target-exceeded-6GiB'
    fi
    [[ -z $stop_reason ]] || break
    if ! printf '{"watcher_pid":%s,"timeout_pid":%s,"sample_id":"%s"}\n' "$$" "$stage_pid" "$id" > "$out/watcher-context.json"; then
      stop_reason=watcher-context-write-failed
      break
    fi
    if ! /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" publish-resource --frame "$frame" --repo "$root"; then
      stop_reason=resource-receipt-publication-failed
      break
    fi
    [[ $interrupted -eq 0 ]] || { stop_reason=signal; break; }
    sleep 1
  done
  if [[ -n $stop_reason || $interrupted -ne 0 ]]; then
    [[ -z $stop_reason ]] || printf '%s\n' "$stop_reason" > "$out/resource-stop.txt"
    /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" stop-owned --frame "$frame" --repo "$root" || stop_reason=owned-stop-unverified-pending
  fi
  set +e
  wait "$stage_pid"
  stage_result=$?
  /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" postflight-owned --frame "$frame" --repo "$root"
  owned_reap_result=$?
  if [[ $owned_reap_result -ne 0 ]]; then
    stop_reason=owned-descendants-unreaped-pending
    printf '%s\n' pending > "$out/owned-reap.state"
  else
    printf '%s\n' done > "$out/owned-reap.state"
  fi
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
  read -r final_target final_free _sample_identity final_registry _registry_identity < "$out/samples/$final_id.values.txt"
else
  final_target=''
  final_free=''
fi
snapshot after; snapshot_result=$?
assert_snapshot after; assert_result=$?
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"; frame_result=$?
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"; output_result=$?
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" compare --frame "$frame" --repo "$root" --baseline "$out/fresh-start.json"; acceptance_result=$?
shasum -a 256 Cargo.lock > "$out/Cargo.lock.after.sha256"; lock_hash_result=$?
freeze_after_complete=1
rust_processes > "$out/remaining-rust-processes.txt"; rust_result=$?
ps -axo pid=,pgid=,ucomm=,args= | awk -v pgid="${stage_group:-none}" '$2 == pgid {print}' > "$out/remaining-stage-group.txt"; group_result=$?
summary_result=0
{
  printf 'gate_exit=%s\nsnapshot_exit=%s\nsnapshot_compare_exit=%s\nframe_compare_exit=%s\noutput_compare_exit=%s\nlock_after_hash_exit=%s\nfinal_sample_exit=%s\nrust_scan_exit=%s\ngroup_scan_exit=%s\n' "$gate_result" "$snapshot_result" "$assert_result" "$frame_result" "$output_result" "$lock_hash_result" "$final_sample_result" "$rust_result" "$group_result" || summary_result=1
  printf 'scope_note=Only narrow cargo/rustc/rustdoc process-name and recorded stage-group observations; no global descendant absence claim\n' || summary_result=1
  printf 'acceptance_compare_exit=%s\n' "$acceptance_result" || summary_result=1
  printf 'unrelated_rust_policy=Observed separately; only owned stage-group absence is a postflight requirement\n' || summary_result=1
} > "$out/postflight-summary.txt" || summary_result=1
printf 'summary_exit=%s\n' "$summary_result" >> "$out/postflight-summary.txt" || summary_result=1
postflight=0
[[ $snapshot_result -eq 0 && $assert_result -eq 0 && $frame_result -eq 0 && $output_result -eq 0 && $acceptance_result -eq 0 && $lock_hash_result -eq 0 && $final_sample_result -eq 0 && $rust_result -eq 0 && $group_result -eq 0 && $summary_result -eq 0 ]] || postflight=1
[[ ! -s "$out/remaining-stage-group.txt" ]] || postflight=1
[[ $final_target =~ ^[0-9]+$ && $final_target -le $target_limit ]] || postflight=1
[[ $final_free =~ ^[0-9]+$ && $final_free -ge 12582912 ]] || postflight=1
if [[ $interrupted -ne 0 ]]; then
  postflight=1
  gate_result=130
fi
printf '%s\n' "$postflight" > "$out/postflight-exit.txt" || exit 4
printf '%s\n' "$gate_result" > "$out/exit.txt" || exit 4
[[ $interrupted -eq 0 ]] || exit 130
[[ $postflight -eq 0 ]] || exit 4
[[ $gate_result -eq 0 ]] || exit 4
printf '0\n' > "$out/shell-postflight-finalized.txt" || exit 4
cleanup_exit "$gate_result"
