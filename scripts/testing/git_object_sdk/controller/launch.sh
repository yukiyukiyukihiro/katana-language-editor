#!/usr/bin/env bash
set -euo pipefail

root=/Users/hiroyuki_furuno/works/private/katana-language-editor
candidate="$root/tmp/acceptance/sdk-dual-graph-fresh-controller-20261023-attempt-02"
frame="$candidate/frame"
guard="$frame/controller/frame_guard.py"
cd "$root"
[[ ${KLE_NONCOMPETING_RUN:-} == 1 ]] || { printf '%s\n' 'explicit KLE_NONCOMPETING_RUN=1 is required' >&2; exit 2; }
[[ -f "$candidate/prepare.complete" && ! -L "$candidate/prepare.complete" ]] || exit 2
[[ ! -e "$candidate/controller.xtrace" ]] || exit 2
python3 -I -S -B "$guard" verify --frame "$frame" --repo "$root"
python3 -I -S -B "$guard" check-priority || { printf '%s\n' 'self niceness must be known and at least 19' >&2; exit 2; }
shasum -a 256 "$0" "$frame/controller/run.sh" "$frame/controller/prepare.sh" \
  "$frame/controller/stages.sh" "$frame/controller/phase.sh" \
  "$frame/controller/measure.py" "$frame/controller/source_freeze.py" \
  "$frame/controller/owned_control.py" "$frame/controller/anchor.sh" \
  "$guard" > "$candidate/launch-inputs-before.sha256"
exec bash -x "$frame/controller/run.sh" 2> "$candidate/controller.xtrace"
