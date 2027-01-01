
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
