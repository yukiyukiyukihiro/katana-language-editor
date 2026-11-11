# この同期EXIT trapは、正常時もwatcherのackまではanchorを解放しない。
hold_stage_exit() {
  local result=$?
  trap - EXIT
  trap '' INT TERM
  if python3 -I -S -B "$OWNED_CONTROL" complete --output "$KLE_GATE_OUTPUT" --exit-code "$result"; then
    exit "$result"
  fi
  printf '%s\n' 'completion protocol failed; anchor pending original timeout' >&2
  while :; do sleep 1; done
}
trap hold_stage_exit EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
