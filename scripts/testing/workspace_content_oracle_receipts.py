"""Bind private comparison executables to an independently frozen build run."""

import hashlib
import json
from pathlib import Path

POLICIES = {
    "reference": ("tools/katana-authoring-oracle", "katana-authoring-oracle",
                  "workspace_content_reference"),
    "consumer": ("tools/kle-storybook-host", "kle-storybook-host",
                 "workspace_content_consumer"),
}
CONTEXT_KEYS = {"run_nonce", "toolchain", "target_triple", "source_snapshot_sha256",
                "root_lock_sha256", "oracle_lock_sha256"}
BUILD_KEYS = {"role", "manifest", "package_id", "bin", "build_args",
              "cargo_build_jobs", "nice", "build_exit_code", "source_after_sha256",
              "artifact_path", "artifact_sha256", "compiler_output_sha256"}


def digest(path):
    value = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for chunk in iter(lambda: stream.read(65536), b""):
            value.update(chunk)
    return value.hexdigest()


def _unique(pairs):
    value = {}
    for key, item in pairs:
        if key in value:
            raise ValueError(f"duplicate build JSON key: {key}")
        value[key] = item
    return value


def _policy(root, role):
    if role not in POLICIES:
        raise ValueError("unknown build role")
    directory, package, target = POLICIES[role]
    manifest = Path(root).resolve() / directory / "Cargo.toml"
    source = manifest.parent / "src" / "bin" / (target + ".rs")
    args = ["build", "--locked", "--offline", "--message-format=json",
            "--manifest-path", str(manifest), "--package", package,
            "--bin", target]
    return manifest, source, target, args


def _context(context):
    if type(context) is not dict or set(context) != CONTEXT_KEYS:
        raise ValueError("invalid independently frozen build context")
    if any(type(value) is not str or not value for value in context.values()):
        raise ValueError("empty or nontext build context")
    if any(c not in "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-"
           for c in context["target_triple"]):
        raise ValueError("target triple is not a single native target component")
    for key in CONTEXT_KEYS:
        if key.endswith("sha256"):
            value = context[key]
            if len(value) != 64 or any(c not in "0123456789abcdef" for c in value):
                raise ValueError("invalid context digest")


def from_cargo_output(root, role, context, package_id, output, exit_code,
                      source_after_sha256, invocation):
    """Called only after the guarded build and its post-build source snapshot."""
    _context(context)
    if type(exit_code) is not int or exit_code != 0:
        raise ValueError("build did not exit successfully")
    if source_after_sha256 != context["source_snapshot_sha256"]:
        raise ValueError("source changed during build")
    if type(package_id) is not str or not package_id:
        raise ValueError("missing independently resolved Cargo package ID")
    manifest, source, target, args = _policy(root, role)
    expected_invocation = {"cargo_args": args, "cargo_build_jobs": 1,
                           "nice": 19, "toolchain": context["toolchain"]}
    if invocation != expected_invocation:
        raise ValueError("build invocation differs from the guarded fixed policy")
    if (type(invocation["cargo_build_jobs"]) is not int
            or type(invocation["nice"]) is not int):
        raise ValueError("invalid observed build resource settings")
    matches = []
    finished = False
    for line in output.decode("utf-8", "strict").splitlines():
        if finished:
            raise ValueError("unexpected Cargo output after build-finished")
        item = json.loads(line, object_pairs_hook=_unique)
        if type(item) is not dict:
            raise ValueError("Cargo message must be an object")
        if item.get("reason") == "build-finished":
            if item.get("success") is not True:
                raise ValueError("Cargo did not report a successful build-finished")
            finished = True
            continue
        if item.get("reason") != "compiler-artifact" or item.get("package_id") != package_id:
            continue
        candidate = item.get("target", {})
        if candidate.get("name") != target or candidate.get("kind") != ["bin"]:
            continue
        if Path(item.get("manifest_path", "")) != manifest:
            raise ValueError("compiler artifact manifest mismatch")
        if Path(candidate.get("src_path", "")) != source:
            raise ValueError("compiler artifact source target mismatch")
        if item.get("profile", {}).get("test") is not False:
            raise ValueError("test artifact cannot stand in for the comparison executable")
        executable = item.get("executable")
        if type(executable) is not str or not Path(executable).is_absolute():
            raise ValueError("compiler artifact has no absolute executable")
        matches.append(executable)
    if len(matches) != 1 or not finished:
        raise ValueError("comparison executable must be emitted exactly once")
    path = Path(matches[0])
    suffix = ".exe" if "windows" in context["target_triple"].split("-") else ""
    expected_path = Path(root).resolve() / "target" / "debug" / (target + suffix)
    if path != expected_path:
        raise ValueError("artifact is outside the fixed owned target location")
    if not path.is_file():
        raise ValueError("comparison executable does not exist")
    if path.resolve(strict=True) != path:
        raise ValueError("comparison executable cannot use symbolic-link aliases")
    return dict(context, role=role, manifest=str(manifest), package_id=package_id,
                bin=target, build_args=args, cargo_build_jobs=1, nice=19,
                build_exit_code=0, source_after_sha256=source_after_sha256,
                artifact_path=str(path), artifact_sha256=digest(path),
                compiler_output_sha256=hashlib.sha256(output).hexdigest())


def validate_pair(root, receipts, context, package_ids, compiler_outputs, invocations,
                  exit_codes, source_after_snapshots):
    """Reconstruct receipts from current run Cargo output, never their own claims."""
    _context(context)
    roles = set(POLICIES)
    if any(type(value) is not dict or set(value) != roles
           for value in (receipts, package_ids, compiler_outputs, invocations,
                         exit_codes, source_after_snapshots)):
        raise ValueError("both fixed build roles are required")
    paths = {}
    for role in POLICIES:
        receipt = receipts[role]
        if type(receipt) is not dict or set(receipt) != CONTEXT_KEYS | BUILD_KEYS:
            raise ValueError("invalid build receipt fields")
        rebuilt = from_cargo_output(
            root, role, context, package_ids[role], compiler_outputs[role],
            exit_codes[role], source_after_snapshots[role], invocations[role])
        if receipt != rebuilt:
            raise ValueError("receipt differs from current frozen Cargo build evidence")
        if any(type(receipt[key]) is not int for key in (
                "cargo_build_jobs", "nice", "build_exit_code")):
            raise ValueError("invalid build resource settings")
        paths[role] = Path(receipt["artifact_path"])
    first, second = paths.values()
    if first.samefile(second) or digest(first) == digest(second):
        raise ValueError("reference and consumer cannot be the same executable")
    return paths
