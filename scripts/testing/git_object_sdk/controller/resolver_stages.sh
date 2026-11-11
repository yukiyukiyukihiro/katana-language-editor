#!/usr/bin/env bash
set -euo pipefail
[[ $# -eq 0 ]] || exit 2
root=/Users/hiroyuki_furuno/works/private/katana-language-editor
out="$root/tmp/acceptance/dependency-owned-resolver-attempt-01"
frame="$out/frame"
[[ ${KLE_GATE_OUTPUT:?} == "$out" ]] || exit 2
OWNED_CONTROL="$frame/controller/owned_control.py"
source "$frame/controller/anchor.sh"
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$frame/controller/resolver_guard.py" wait-ready
/Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$frame/controller/resolver_guard.py" collect
