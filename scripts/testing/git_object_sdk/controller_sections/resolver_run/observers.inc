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
