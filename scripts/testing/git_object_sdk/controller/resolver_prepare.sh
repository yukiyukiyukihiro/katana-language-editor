#!/usr/bin/env bash
set -euo pipefail
[[ $# -eq 0 ]] || exit 2
root=/Users/hiroyuki_furuno/works/private/katana-language-editor
out="$root/tmp/acceptance/dependency-owned-resolver-attempt-01"
cd "$root"
[[ -d "$out/frame" && ! -L "$out/frame" && ! -e "$out/prepare.complete" ]] || exit 2
exec /Users/hiroyuki_furuno/.pyenv/versions/3.14.3/bin/python3.14 -I -S -B "$out/controller/resolver_guard.py" prepare
