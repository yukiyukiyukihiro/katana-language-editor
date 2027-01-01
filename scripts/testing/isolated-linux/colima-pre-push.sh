#!/usr/bin/env bash
set -euo pipefail

fail() {
    printf 'isolated-linux: %s\n' "$1" >&2
    exit 2
}

check_checkout() {
    local current changes
    current=$(git rev-parse --verify HEAD) || return 1
    changes=$(git --no-optional-locks status --porcelain --untracked-files=all) || return 1
    [[ "$current" == "$head" && -z "$changes" ]] || fail 'checkout changed during pre-push'
}

root=$(pwd -P)
[[ "$root" == "$(git rev-parse --show-toplevel)" && -d .git && ! -L .git ]] ||
    fail 'expected the in-place repository root'
script=scripts/testing/isolated-linux/colima-pre-push.sh

# Git本体と認証情報はホストに残し、同じ作業ツリーでLinuxの所有権検査を行う。
if [[ "$(uname -s)" == Darwin ]]; then
    [[ $# == 0 ]] || fail 'unexpected host arguments'
    command -v colima >/dev/null || fail 'pre-push requires a running Colima Linux VM'
    head=$(git rev-parse --verify HEAD)
    check_checkout
    reference=${KATANA_REPO:-$root/../katana}
    [[ "$reference" != *$'\n'* && "$root" != *$'\n'* ]] || fail 'invalid checkout path'
    request=$(mktemp -d .git/kle-pre-push.XXXXXXXXXXXX)
    trap 'rm -f "$request/input" "$request/complete"; rmdir "$request"' EXIT
    printf '%s\n' "$root" "$head" "$reference" "${KATANA_DOCKER_CACHE:-1}" "${CI:+1}" >"$request/input"
    colima ssh -- bash "$script" "$request"
    [[ -f "$request/complete" && ! -L "$request/complete" && "$(<"$request/complete")" == "$head" ]] ||
        fail 'missing Linux pre-push completion'
    check_checkout
    exit 0
fi

[[ "$(uname -s)" == Linux && $# == 1 && "$1" =~ ^\.git/kle-pre-push\.[a-zA-Z0-9]{12}$ ]] ||
    fail 'expected Linux and a shared pre-push request'
request=$1
[[ -d "$request" && ! -L "$request" && -f "$request/input" && ! -L "$request/input" &&
    ! -e "$request/complete" && ! -L "$request/complete" ]] || fail 'missing or stale pre-push request'
mapfile -t fields <"$request/input"
[[ ${#fields[@]} == 5 && "${fields[0]}" == "$root" ]] || fail 'host and Linux checkout differ'
head=${fields[1]}
check_checkout
export KATANA_REPO=${fields[2]} KATANA_DOCKER_CACHE=${fields[3]} CI=${fields[4]}
bash scripts/testing/run-isolated-linux.sh pre-push
check_checkout
# SSHの終了値だけでは共有先の取り違えを排除できない。
set -C
printf '%s\n' "$head" >"$request/complete"
