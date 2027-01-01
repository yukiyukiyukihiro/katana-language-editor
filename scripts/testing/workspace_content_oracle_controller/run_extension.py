"""Explicit, match-counted extension of the hash-pinned outer controller."""

from .baseline import patch_exact

COMMAND = 'python3 -B "$root/scripts/testing/workspace_content_oracle_controller.py"'


def extend_run(text):
    text = patch_exact(text, "stage_pid=''\nstage_group=''", "stage_pid=''\nstage_group=''\nadmission_pid=''\nadmission_reaped=0")
    text = patch_exact(text, "  trap 'exit 130' INT TERM", """  if [[ -n $admission_pid ]]; then
    wait "$admission_pid" || true
    admission_pid=''
  fi
  trap 'exit 130' INT TERM""")
    text = patch_exact(text,
        '  gtimeout --kill-after=10s "${budget}s" bash "$stage" > "$out/execution.log" 2>&1 &',
        '''  mkfifo "$out/controller.channel" || fail 'cannot create admission channel'
  exec 8<>"$out/controller.channel"
  gtimeout --kill-after=10s "${budget}s" nice -n 19 bash "$stage" 7<"$out/controller.channel" 8>&- > "$out/execution.log" 2>&1 &''')
    text = patch_exact(text, '  while kill -0 "$stage_pid" 2>/dev/null; do', '''  while kill -0 "$stage_pid" 2>/dev/null; do
    if [[ -e "$out/producer-stop-request.json" ]]; then stop_reason=producer-requested-owned-cleanup; break; fi
    if [[ -n $admission_pid && $admission_reaped -eq 0 ]] && ! kill -0 "$admission_pid" 2>/dev/null; then
      admission_result=0
      wait "$admission_pid" || admission_result=$?
      admission_reaped=1
      printf '%s\\n' "$admission_result" > "$out/admission-exit.txt"
      if [[ $admission_result != 0 ]]; then stop_reason=admission-failed; break; fi
    fi''')
    text = patch_exact(text, '    sleep 1', '''    if [[ -z $admission_pid && -f "$out/controller-channel.ready.json" && -f "$out/registered-stage.json" ]]; then
      gtimeout --kill-after=0.1s 1s ''' + COMMAND + ''' issue --frame "$out" --controller-pid "$$" --stage-pgid "$stage_pid" --deadline "$deadline" --channel-fd 8 > "$out/admission.stdout" 2> "$out/admission.stderr" &
      admission_pid=$!
    fi
    sleep 1''')
    text = patch_exact(text, '  stage_result=$?\n  if [[ $interrupted', '''  stage_result=$?
  if [[ -n $admission_pid ]]; then
    if [[ $admission_reaped -eq 0 ]]; then
      wait "$admission_pid"
      admission_result=$?
    fi
    printf '%s\\n' "$admission_result" > "$out/admission-exit.txt"
    admission_pid=''
    [[ $admission_result -eq 0 ]] || stage_result=4
  fi
  exec 8>&-
  if [[ $interrupted''')
    return text
