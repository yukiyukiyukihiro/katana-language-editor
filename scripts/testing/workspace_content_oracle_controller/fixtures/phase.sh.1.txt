#!/usr/bin/env bash
set -euo pipefail

if (( $# < 2 )); then
  printf 'usage: phase.sh OUTFILE HELPER [ARGS...]\n' >&2
  exit 2
fi

outfile=$1
helper=$2
shift 2
call_id=${outfile##*/}
if [[ ! $call_id =~ ^[A-Za-z0-9._-]+$ ]]; then
  printf 'OUTFILE basename must contain only ASCII letters, digits, dot, underscore, or hyphen\n' >&2
  exit 2
fi

set -C
exec 3>"$outfile"
printf 'call=%s phase=shell-pre-exec pid=%s\n' "$call_id" "$$" >&3
export KLE_PHASE_CALL_ID=$call_id
exec /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3 -I -S -B "$helper" --trace-phases "$@"
