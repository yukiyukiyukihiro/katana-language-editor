#!/usr/bin/env bash

cleanup_build_output() {
    local mount_source mount_target
    local -a cleanup_command
    [[ -n "$build_target_dir" ]] || return 0
    [[ "$build_target_dir" == "$run_dir/build-target" ]] || return 1
    [[ ! -e "$build_target_dir" && ! -L "$build_target_dir" ]] && return 0
    [[ -d "$run_dir" && ! -L "$run_dir" && -d "$build_target_dir" && ! -L "$build_target_dir" ]] || return 1
    cleanup_command=(python3 -B - "$build_target_dir")
    case "${OSTYPE:-}" in
        msys*|cygwin*)
            # WHY: Linux の fd ベース削除を使い、Windows のパス走査と削除の競合を避ける。
            [[ "$image_id" =~ ^sha256:[0-9a-f]{64}$ ]] || return 1
            mount_source=$(docker_path "$run_dir") || return 1
            mount_target="/run/${run_dir##*/}"
            cleanup_command=(docker_cli run --rm --interactive --label "$run_label"
                --network none --read-only --cap-drop ALL --security-opt no-new-privileges
                --user "$host_uid:$host_gid" --workdir /run
                --mount "type=bind,source=$mount_source,target=$mount_target"
                --entrypoint python3 "$image_id" -B - "$mount_target/build-target")
            ;;
        *)
            if rmdir "$build_target_dir" 2>/dev/null; then return 0; fi
            ;;
    esac
    "${cleanup_command[@]}" <<'PYTHON'
from pathlib import Path
import shutil
import sys

target = Path(sys.argv[1])
if not target.exists() and not target.is_symlink():
    sys.exit(0)
if not target.is_dir() or target.resolve() != target or not target.parent.name.startswith("run."):
    sys.exit("invalid isolated build output")
if not shutil.rmtree.avoids_symlink_attacks:
    sys.exit("isolated build output cannot be safely removed on this host")
# WHY: 実行の証跡が出力内にある場合は実行ディレクトリへ退避する。
evidence = target.parent / "build-evidence"
suffixes = {".log", ".raw", ".json", ".jsonl", ".png", ".xwd", ".xml",
            ".profraw", ".profdata", ".lcov", ".md", ".txt", ".pdf"}
for path in target.rglob("*"):
    relative = path.relative_to(target)
    if (path.is_symlink() or not path.is_file() or path.suffix.lower() not in suffixes
            or ".fingerprint" in relative.parts or path.name in {".rustc_info.json", ".future-incompat-report.json"}):
        continue
    destination = evidence / relative
    if path.resolve() != path or destination.resolve() != destination or destination.exists():
        sys.exit("isolated build evidence destination is not safe")
    destination.parent.mkdir(parents=True, exist_ok=True)
    path.rename(destination)
shutil.rmtree(target)
PYTHON
}

cleanup() {
    local result=$1 cleanup_failed=0 cleanup_quiesced=1
    trap - EXIT
    cleanup_active=1
    cleanup_owned_phase || cleanup_failed=1
    if [[ "$containers_started" == 1 ]]; then
        collect_client || cleanup_failed=1
        cleanup_containers || cleanup_failed=1
    fi
    if [[ "$cleanup_failed" == 0 ]]; then
        if ! cleanup_build_output; then
            cleanup_failed=1
            # WHY: Docker CLI が終了しても、起動済みの回収コンテナが残る場合がある。
            if [[ -n "$run_label" ]] && ! cleanup_containers; then
                printf 'isolated-linux: cleanup container state uncertain; lock retained\n' >&2
                cleanup_quiesced=0
            fi
        fi
        if [[ "$cleanup_quiesced" == 1 ]]; then
            release_runner_resources || cleanup_failed=1
        fi
    else
        printf 'isolated-linux: cleanup incomplete; lock retained: %s\n' "$lock_dir" >&2
    fi
    if [[ "$cleanup_failed" != 0 ]]; then
        if [[ "$ipc_state" != none ]]; then
            printf 'isolated-linux: ownership diagnostics retained: %s (lock %s)\n' "$ipc_dir" "$lock_dir" >&2
        fi
        printf 'isolated-linux: cleanup failed (original exit %s, lock state %s)\n' "$result" "$lock_state" >&2
        if [[ "$result" == 0 ]]; then result=1; fi
    fi
    if [[ "$result" == 0 && "$pending_signal" != 0 ]]; then result=$pending_signal; fi
    exit "$result"
}
