use crate::release_gate::ReleaseGateAudit;
use manifest::LockedHistoryManifest;

#[path = "release_gate_locked_history/cache.rs"]
mod cache;
#[path = "release_gate_locked_history/manifest.rs"]
mod manifest;

const PARENT_RECIPE: &str = "katana-authoring-oracle-check";
const LOCKED_RECIPE: &str = "katana-locked-history-oracle-check";
pub(super) const LOCKED_COMMAND: &str = "CARGO_TARGET_DIR=\"{{KATANA_AUTHORING_ORACLE_TARGET}}\" {{CARGO}} test --manifest-path tools/katana-authoring-oracle/history-locked/Cargo.toml --locked";
pub(super) const FETCH_COMMAND: &str = "cargo fetch --locked --manifest-path /workspace/tools/katana-authoring-oracle/history-locked/Cargo.toml";
/* WHY: 親レビュー済みの実行導線を固定し、外部コマンド自体の正しさとは分けて検査する。 */
const PREPARE_PREFIX: &str = r#"set -euo pipefail
fail() {
printf 'isolated-linux: %s\n' "$1" >&2
exit 2
}
stage='test'
if [[ $# -eq 2 && "$1" == prepare ]]; then
stage=prepare
shift
fi
[[ $# -eq 1 ]] || fail 'expected unit, pre-push, prepare unit, or prepare pre-push'
case "$1" in
unit) task=unit-test ;;
pre-push) task=pre-push-check ;;
*) fail 'mode must be unit or pre-push' ;;
esac
[[ -d /workspace && -r /workspace/.git ]] || fail 'repository source or .git is unavailable'
awk '$5 == "/workspace" && $6 ~ /(^|,)ro(,|$)/ { found=1 } END { exit !found }' /proc/self/mountinfo \
|| fail '/workspace must be a read-only bind mount'
[[ ! -e /var/run/docker.sock && ! -L /var/run/docker.sock \
&& ! -e /run/docker.sock && ! -L /run/docker.sock ]] \
|| fail 'Docker socket must not be available'
[[ -w /workspace/target && -w /workspace/tmp && -w /cache && -w /d2-evidence ]] \
|| fail 'isolated output mounts are not writable'
[[ -d /katana && -r /katana/.git ]] \
|| fail 'fixed KatanA reference seed is unavailable'
awk '$5 == "/katana" && $6 ~ /(^|,)ro(,|$)/ { found=1 } END { exit !found }' /proc/self/mountinfo \
|| fail '/katana must be a read-only bind mount'
python3 -B /workspace/scripts/testing/isolated-linux/reference_seed.py verify \
--manifest /workspace/docs/v0-1-0-source-closure-roots.json \
--seed /katana
mkdir -p /tmp/kle-home
export HOME=/tmp/kle-home
export CARGO_HOME=/cache
export CARGO_TARGET_DIR=/workspace/target
export KLE_D2_LOCAL_EVIDENCE_DIR=/d2-evidence
export CARGO_BUILD_JOBS=1
export JOBS=1
export TMPDIR=/tmp
git config --global --add safe.directory /workspace"#;
const PREPARE_BLOCK: &[&str] = &[
    "if [[ \"$stage\" == prepare ]]; then",
    "cargo fetch --locked --manifest-path /workspace/Cargo.toml",
    "if [[ \"$task\" == pre-push-check ]]; then",
    "cargo fetch --locked --manifest-path /workspace/tools/katana-authoring-oracle/Cargo.toml",
    "cargo fetch --locked --manifest-path /workspace/tools/katana-authoring-oracle/formatting-reference/Cargo.toml",
    FETCH_COMMAND,
    "fi",
    "exit 0",
    "fi",
];
const ACCEPTANCE_MKDIR: &str = "mkdir -p /workspace/tmp/acceptance";
const OFFLINE_EXPORT: &str = "export CARGO_NET_OFFLINE=true";
pub(super) const FINAL_EXEC: &str = "exec xvfb-run --auto-servernum --server-args='-screen 0 1280x1024x24 -nolisten tcp' bash /workspace/scripts/testing/isolated-linux/with-dependency-cache.sh just JOBS=1 \"$task\"";
pub(super) struct LockedHistoryGate;

impl LockedHistoryGate {
    pub(super) fn validate(
        justfile: &[&str],
        manifest_source: &str,
        entrypoint: &str,
    ) -> Result<(), String> {
        validate_recipes(justfile)?;
        LockedHistoryManifest::validate(manifest_source)?;
        cache::validate()?;
        validate_fetch(entrypoint)
    }
}

fn validate_recipes(lines: &[&str]) -> Result<(), String> {
    validate_parent_dependency(lines)?;
    validate_recipe_header(lines)?;
    validate_recipe_command(lines)
}

fn validate_parent_dependency(lines: &[&str]) -> Result<(), String> {
    let parent_deps = ReleaseGateAudit::dependencies_for_recipe(lines, PARENT_RECIPE)?;
    if parent_deps.contains(&LOCKED_RECIPE) {
        return Ok(());
    }
    Err(format!("{PARENT_RECIPE} must depend on {LOCKED_RECIPE}"))
}

fn validate_recipe_header(lines: &[&str]) -> Result<(), String> {
    let header = format!("{LOCKED_RECIPE}:");
    let headers = lines
        .iter()
        .filter(|line| line.starts_with(&header))
        .collect::<Vec<_>>();
    if headers.len() == 1 && headers.first().copied().copied() == Some(header.as_str()) {
        return Ok(());
    }
    Err("locked-history must have exactly one unmodified recipe header".into())
}

fn validate_recipe_command(lines: &[&str]) -> Result<(), String> {
    let normalized = lines
        .iter()
        .map(|line| {
            if line.trim().is_empty() || line.trim().starts_with('#') {
                ""
            } else {
                *line
            }
        })
        .collect::<Vec<_>>();
    let body = ReleaseGateAudit::recipe_body_lines(&normalized, LOCKED_RECIPE)?;
    let commands = body
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();
    if commands != [LOCKED_COMMAND] {
        return Err(
            "locked-history recipe must run only its exact locked manifest test command".into(),
        );
    }
    Ok(())
}

fn validate_fetch(entrypoint: &str) -> Result<(), String> {
    if entrypoint.split('\n').next() != Some("#!/usr/bin/env bash") {
        return Err(
            "isolated Linux entrypoint must start with the exact bash shebang on its physical first line"
                .into(),
        );
    }
    let lines = entrypoint
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect::<Vec<_>>();
    let fetch_count = lines.iter().filter(|line| **line == FETCH_COMMAND).count();
    let block_count = lines
        .windows(PREPARE_BLOCK.len())
        .filter(|window| *window == PREPARE_BLOCK)
        .count();
    if fetch_count != 1 || block_count != 1 {
        return Err("isolated Linux preparation must contain exactly one canonical locked-history fetch block".into());
    }
    let block_start = find_prepare_block(&lines)?;
    let block_end = block_start + PREPARE_BLOCK.len();
    validate_prepare_prefix(&lines, block_start)?;
    if lines[block_end..] != [ACCEPTANCE_MKDIR, OFFLINE_EXPORT, FINAL_EXEC] {
        return Err("isolated Linux fetch block must be followed only by acceptance directory creation, offline mode, and the final xvfb-run exec".into());
    }
    Ok(())
}

fn find_prepare_block(lines: &[&str]) -> Result<usize, String> {
    lines
        .windows(PREPARE_BLOCK.len())
        .position(|window| window == PREPARE_BLOCK)
        .ok_or_else(|| "isolated Linux preparation is missing its canonical fetch block".into())
}

fn validate_prepare_prefix(lines: &[&str], block_start: usize) -> Result<(), String> {
    if !lines[..block_start]
        .iter()
        .copied()
        .eq(PREPARE_PREFIX.lines())
    {
        return Err(
            "isolated Linux entrypoint must retain its canonical preparation prefix".into(),
        );
    }
    Ok(())
}
