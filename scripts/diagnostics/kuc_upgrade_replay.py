"""Replay the tracked Storybook KUC regressions; not native or release evidence."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from parity_run_state import digest, exclusive, source_identity, write_json
from parity_test_log import parse_listing


ROOT = Path(__file__).resolve().parents[2]
MANIFEST = "docs/v0-1-0-kuc-upgrade-replays.json"
SCOPES = {
    "host": ("kle-storybook-host", ("--lib",), "lib", "kle_storybook_host"),
    "app": ("kle-storybook", ("--bin", "kle-storybook"), "bin", "kle-storybook"),
}
TEST_ID = re.compile(r"[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*", re.ASCII)


def unique_object(pairs: list[tuple[str, object]]) -> dict:
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate manifest key: {key}")
        result[key] = value
    return result


def parse_manifest(raw: bytes) -> dict[str, list[str]]:
    data = json.loads(raw, object_pairs_hook=unique_object)
    if (not isinstance(data, dict) or data.keys() != {"schema_version", *SCOPES}
            or type(data["schema_version"]) is not int or data["schema_version"] != 1):
        raise ValueError("invalid replay manifest schema")
    for scope in SCOPES:
        ids = data[scope]
        if (not isinstance(ids, list) or not ids
                or any(not isinstance(name, str) or not TEST_ID.fullmatch(name) for name in ids)
                or ids != sorted(set(ids))):
            raise ValueError(f"expected nonempty, sorted, unique exact IDs for {scope}")
    return {scope: data[scope] for scope in SCOPES}


def owned_target(root: Path) -> Path:
    scratch_value = os.environ.get("RUST_VERIFY_SCRATCH_DIR")
    target_value = os.environ.get("CARGO_TARGET_DIR")
    if not scratch_value or not target_value or os.environ.get("CARGO_BUILD_JOBS") != "1":
        raise ValueError("run inside the existing rust-verify wrapper with one build job")
    scratch = Path(scratch_value).resolve(strict=True)
    target = Path(target_value).resolve()
    if not scratch.is_dir() or scratch.is_relative_to(root) or target != scratch / "target":
        raise ValueError("expected the dedicated rust-verify target outside the checkout")
    return target


def fresh_output(root: Path, requested: Path) -> Path:
    base = root / "tmp/acceptance"
    output = requested.resolve()
    if base.resolve() != base or not output.is_relative_to(base) or output == base:
        raise ValueError(f"expected a fresh directory under {base}")
    output.mkdir(parents=True)
    return output


def select_executable(raw: bytes, root: Path, target: Path, scope: str) -> Path:
    package, _, kind, name = SCOPES[scope]
    manifest = str(root / "tools" / package / "Cargo.toml")
    matches = []
    for line in raw.splitlines():
        item = json.loads(line)
        if not isinstance(item, dict):
            raise ValueError("expected Cargo JSON messages")
        if item.get("reason") != "compiler-artifact" or item.get("manifest_path") != manifest:
            continue
        info, profile = item.get("target"), item.get("profile")
        if not isinstance(info, dict) or not isinstance(profile, dict):
            raise ValueError(f"invalid Cargo artifact for {scope}")
        if info.get("kind") == [kind] and info.get("name") == name and profile.get("test") is True:
            matches.append(item.get("executable"))
    if len(matches) != 1 or not isinstance(matches[0], str) or not Path(matches[0]).is_absolute():
        raise ValueError(f"expected one Cargo test executable for {scope}")
    binary = Path(matches[0]).resolve(strict=True)
    if not binary.is_relative_to(target) or not binary.is_file() or not os.access(binary, os.X_OK):
        raise ValueError(f"test executable is not executable inside the owned target: {scope}")
    return binary


def passed_exact(raw: bytes, name: str, population: int, exit_code: int | None) -> bool:
    if exit_code != 0 or population < 1 or not raw.endswith(b"\n"):
        return False
    lines = [line for line in raw.splitlines() if line]
    test_id = name.encode("ascii")
    if len(lines) < 3 or lines[0] != b"running 1 test":
        return False
    prefix = b"test " + test_id + b" ... "
    if lines[1] == prefix + b"ok":
        end_of_row = 2
    elif lines[1].startswith(prefix):
        # Storybook の直接出力が libtest の結果行を分断することがある。
        diagnostic = lines[1][len(prefix):]
        end_of_row = 2
        if diagnostic:
            if not re.fullmatch(rb"DiagnosticSample \{ .* \}", diagnostic):
                return False
        while end_of_row < len(lines) and re.fullmatch(
                rb"DiagnosticSample \{ .* \}", lines[end_of_row]):
            end_of_row += 1
        if (not diagnostic and end_of_row == 2) or lines[end_of_row:end_of_row + 1] != [b"ok"]:
            return False
        end_of_row += 1
    else:
        return False
    summary = (f"test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; "
               f"{population - 1} filtered out; finished in ").encode("ascii")
    if not re.fullmatch(re.escape(summary) + rb"[0-9]+\.[0-9]+s", lines[-1]):
        return False
    body = lines[end_of_row:-1]
    # 収録された診断本文ではなく、libtest の成功索引で実行 ID を照合する。
    index = [b"successes:", b"    " + test_id]
    return body == [b"successes:", *index] or (
        len(body) >= 5
        and body[:2] == [b"successes:", b"---- " + test_id + b" stdout ----"]
        and body[-2:] == index
    )


def capture(cwd: Path, output: Path, lease: int, stem: str, command: list[str]) -> dict:
    stdout, stderr = f"{stem}.stdout", f"{stem}.stderr"
    result = dict(command=command, stdout=stdout, stderr=stderr, exit_code=None)
    with (output / stdout).open("xb") as out, (output / stderr).open("xb") as err:
        try:
            result["exit_code"] = subprocess.run(
                command, cwd=cwd, stdout=out, stderr=err, pass_fds=(lease,), check=False,
            ).returncode
        except OSError as error:
            result["error"] = str(error)
    return result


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
        before = source_identity(root)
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
            build = capture(root, output, lease, f"build-{scope}", [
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
        if len(binaries) == 2 and binaries["host"].samefile(binaries["app"]):
            raise ValueError("host and app resolved to the same test executable")
        listed = {}
        package_roots = {scope: root / "tools" / spec[0] for scope, spec in SCOPES.items()}
        for scope, binary in binaries.items():
            try:
                result["binaries"][scope] = dict(path=str(binary), sha256_before=digest(binary))
                listing = capture(package_roots[scope], output, lease, f"list-{scope}", [
                    str(binary), "--list",
                ])
                result["listings"][scope] = listing
                if listing["exit_code"] != 0:
                    raise ValueError(f"test listing did not succeed: {scope}")
                listed[scope] = parse_listing((output / listing["stdout"]).read_bytes())
            except (OSError, ValueError) as error:
                errors.append(str(error))
        if source_identity(root) != before:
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
                test.update(capture(package_roots[scope], output, lease, f"test-{index:02}", [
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
        after = source_identity(root)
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


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        target = owned_target(ROOT)
        with exclusive(ROOT / "tmp/verification/kuc-upgrade-replay") as lease:
            output = fresh_output(ROOT, args.output)
            cargo = [os.environ.get("RTK") or "rtk", "proxy", "cargo"]
            print(f"KUC upgrade replay evidence: {output}", flush=True)
            return 0 if run(ROOT, output, target, cargo, lease) else 1
    except (OSError, ValueError) as error:
        print(f"KUC upgrade replay: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
