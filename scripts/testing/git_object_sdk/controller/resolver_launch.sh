#!/usr/bin/env bash
set -euo pipefail
[[ $# -eq 0 ]] || exit 2
root=/Users/hiroyuki_furuno/works/private/katana-language-editor
out="$root/tmp/acceptance/dependency-owned-resolver-attempt-01"
guard="$out/frame/controller/resolver_guard.py"
cd "$root"
[[ ${KLE_NONCOMPETING_RUN:-} == 1 && ! -e "$out/controller.xtrace" ]] || exit 2
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" check-priority
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$guard" verify
exec bash -x "$out/frame/controller/resolver_run.sh" 2> "$out/controller.xtrace"
