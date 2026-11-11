#!/usr/bin/env bash
set -euo pipefail

root=/Users/hiroyuki_furuno/works/private/katana-language-editor
candidate="$root/tmp/acceptance/sdk-dual-graph-fresh-controller-20261023-attempt-02"
frame="$candidate/frame"
source_controller="$candidate/controller"
guard="$source_controller/frame_guard.py"
cd "$root"

[[ -d "$root/scripts/testing/git_object_sdk" && ! -L "$root/scripts/testing/git_object_sdk" ]] \
  || { printf '%s\n' 'adopted stable SDK engine is missing; candidate after/ fallback is forbidden' >&2; exit 2; }
[[ -d "$frame" && ! -L "$frame" ]] || { printf '%s\n' 'Main must create the fresh frame and save actual before/after inputs first' >&2; exit 2; }
[[ ! -L "$candidate" && ! -L "$candidate/controller" ]] || { printf '%s\n' 'candidate controller paths cannot be symlinks' >&2; exit 2; }
for path in before.toml after.toml baseline.json parent-observation.json sdk-pin-selection.json; do
  [[ -f "$frame/$path" && ! -L "$frame/$path" ]] || { printf 'required Main input is missing: %s\n' "$path" >&2; exit 2; }
done
[[ ! -e "$frame/freeze.json" && ! -e "$frame/metadata-full.json" && ! -L "$frame/metadata-full.json" && ! -e "$frame/metadata.json" && ! -e "$frame/generation.json" \
  && ! -e "$frame/generation-attempt-consumed.json" && ! -L "$frame/generation-attempt-consumed.json" \
  && ! -e "$frame/target-cfg.txt" && ! -L "$frame/target-cfg.txt" && ! -e "$frame/cargo-context.json" && ! -L "$frame/cargo-context.json" \
  && ! -e "$candidate/prepare.complete" ]] || { printf '%s\n' 'prepared frame is immutable; never retry in place' >&2; exit 2; }
[[ ! -L "$source_controller" && -f "$guard" && ! -L "$guard" ]] || exit 2
mkdir "$frame/controller"
for name in prepare.sh launch.sh run.sh stages.sh phase.sh measure.py source_freeze.py frame_guard.py owned_control.py anchor.sh; do
  [[ -f "$source_controller/$name" && ! -L "$source_controller/$name" ]] || exit 2
  cp "$source_controller/$name" "$frame/controller/$name"
done

python3 -I -S -B "$frame/controller/frame_guard.py" seal --frame "$frame" --repo "$root"
python3 -I -S -B "$frame/controller/frame_guard.py" verify --frame "$frame" --repo "$root"
git ls-files --cached --others --exclude-standard -z > "$candidate/source-paths.raw.nul"
while IFS= read -r -d '' path; do [[ $path == Cargo.lock ]] || printf '%s\0' "$path"; done \
  < "$candidate/source-paths.raw.nul" > "$candidate/source-paths.nul"
printf '%s\0' "$candidate/controller/prepare.sh" "$candidate/controller/launch.sh" \
  "$candidate/controller/run.sh" "$candidate/controller/stages.sh" \
  "$candidate/controller/phase.sh" "$candidate/controller/measure.py" \
  "$candidate/controller/source_freeze.py" "$candidate/controller/frame_guard.py" \
  "$candidate/controller/owned_control.py" "$candidate/controller/anchor.sh" \
  >> "$candidate/source-paths.nul"
LC_ALL=C sort -zu "$candidate/source-paths.nul" > "$candidate/source-paths.sorted.nul"
python3 -I -S -B "$frame/controller/source_freeze.py" hash-source-list "$candidate/source-paths.sorted.nul" \
  > "$candidate/source.sha256"
shasum -a 256 "$frame/controller/source_freeze.py" >> "$candidate/source.sha256"
shasum -a 256 "$frame/freeze.json" "$frame/before.toml" > "$candidate/prepare.sha256"
printf '%s\n' 'fresh-frame-prepared-unexecuted' > "$candidate/prepare.complete"
