from hashlib import sha256
from itertools import combinations
import subprocess
from pathlib import Path

from parity_run_state import digest, source_identity, write_json
from parity_test_log import parse_listing
from kuc_upgrade_replay_core import *


def _source_identity(root):
    import kuc_upgrade_replay
    return kuc_upgrade_replay.source_identity(root)


def _capture(*args):
    import kuc_upgrade_replay
    return kuc_upgrade_replay.capture(*args)


def run(root: Path, output: Path, target: Path, cargo: list[str], lease: int) -> bool:
    result = dict(passed=False, builds={}, listings={}, binaries={}, tests=[], errors=[])
    errors = result["errors"]
    try:
        tracked = subprocess.run(
            ["git", "ls-files", "--error-unmatch", "--", MANIFEST],
            cwd=root, capture_output=True, check=False,
        )
        if tracked.returncode != 0:
            raise ValueError(f"expected a Git-tracked replay manifest: {MANIFEST}")
        before = _source_identity(root)
        write_json(output / "source.before.json", before)
        result["source_sha256_before"] = digest(output / "source.before.json")
        result["lock_sha256_before"] = before["files"]["Cargo.lock"]
        manifest = root / MANIFEST
        raw = manifest.read_bytes()
        if manifest.resolve() != manifest or sha256(raw).hexdigest() != before["files"].get(MANIFEST):
            raise ValueError("replay manifest is not bound to the candidate source")
        selected = parse_manifest(raw)
        tests = [dict(scope=scope, id=name, status="unavailable", exit_code=None)
                 for scope, names in selected.items() for name in names]
        result["tests"] = tests
        binaries = {}
        for scope, (package, flags, _, _) in SCOPES.items():
            build = _capture(root, output, lease, f"build-{scope}", [
                *cargo, "test", "--locked", "--no-run", "--message-format=json",
                "--color", "never", "-p", package, *flags,
            ])
            result["builds"][scope] = build
            try:
                if build["exit_code"] != 0:
                    raise ValueError(f"Cargo build did not succeed: {scope}")
                binaries[scope] = select_executable(
                    (output / build["stdout"]).read_bytes(), root, target, scope,
                )
            except (OSError, ValueError) as error:
                errors.append(str(error))
        for left, right in combinations(binaries, 2):
            if binaries[left].samefile(binaries[right]):
                raise ValueError(f"{left} and {right} resolved to the same test executable")
        listed = {}
        package_roots = {scope: root / "tools" / spec[0] for scope, spec in SCOPES.items()}
        for scope, binary in binaries.items():
            try:
                result["binaries"][scope] = dict(path=str(binary), sha256_before=digest(binary))
                listing = _capture(package_roots[scope], output, lease, f"list-{scope}", [
                    str(binary), "--list",
                ])
                result["listings"][scope] = listing
                if listing["exit_code"] != 0:
                    raise ValueError(f"test listing did not succeed: {scope}")
                listed[scope] = parse_listing((output / listing["stdout"]).read_bytes())
            except (OSError, ValueError) as error:
                errors.append(str(error))
        if _source_identity(root) != before:
            errors.append("source or lock drift before exact replays")
            listed.clear()
        for index, test in enumerate(tests):
            scope, name = test["scope"], test["id"]
            if scope not in listed:
                continue
            if name not in listed[scope]:
                test["status"] = "missing"
                continue
            try:
                binary = binaries[scope]
                if digest(binary) != result["binaries"][scope]["sha256_before"]:
                    raise ValueError(f"test executable drift before replay: {scope}")
                test.update(_capture(package_roots[scope], output, lease, f"test-{index:02}", [
                    str(binary), "--exact", name, "--test-threads=1", "--color", "never",
                    "--show-output",
                ]))
                test["status"] = "passed" if passed_exact(
                    (output / test["stdout"]).read_bytes(), name, len(listed[scope]), test["exit_code"],
                ) else "failed"
            except (OSError, ValueError) as error:
                test.update(status="failed", error=str(error))
            write_json(output / "result.json", result)
        for scope, info in result["binaries"].items():
            try:
                info["sha256_after"] = digest(binaries[scope])
                if info["sha256_before"] != info["sha256_after"]:
                    raise ValueError(f"test executable drift after replay: {scope}")
            except (OSError, ValueError) as error:
                errors.append(str(error))
        after = _source_identity(root)
        write_json(output / "source.after.json", after)
        result["source_sha256_after"] = digest(output / "source.after.json")
        result["lock_sha256_after"] = after["files"]["Cargo.lock"]
        if before != after:
            errors.append("source or lock drift after exact replays")
        result["passed"] = not errors and all(test["status"] == "passed" for test in tests)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        errors.append(str(error))
    write_json(output / "result.json", result)
    return result["passed"]
