"""Only supported CLI: python -m scripts.testing.git_object_sdk.audit."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import sys
import tomllib

from . import audit_core, contract, evidence as E, generation as G

ROOT = Path(__file__).resolve().parents[3]
INPUTS = ("metadata-full.json", "metadata.json", "target-cfg.txt", "cargo-context.json", "before.toml", "after.toml", "baseline.json", "generation.json", "freeze.json", "sdk-pin-selection.json")
CONTROLLERS = ("prepare.sh", "launch.sh", "run.sh", "stages.sh", "phase.sh", "measure.py", "source_freeze.py", "frame_guard.py", "owned_control.py", "anchor.sh")
TEST_RESOURCES = ("actual-frame/metadata.json", "v2-negative-control/audit_core.py",
                  "v2-negative-control/generation.py", "v2-negative-control/generation-receipts.inc",
                  "provenance.json")


def canonical_sha(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def safe_path(path, directory=False):
    path = Path(os.path.abspath(path))
    for part in (path, *path.parents):
        if part.is_symlink():
            raise ValueError(f"symlink path is forbidden: {part}")
    if not (path.is_dir() if directory else path.is_file()):
        raise ValueError(f"missing regular {'directory' if directory else 'input'}: {path}")
    return path


def snapshot(paths):
    return {str(path): E.sha(safe_path(path)) for path in paths}


def unchanged(values):
    for path, checksum in values.items():
        if E.sha(safe_path(path)) != checksum:
            raise ValueError(f"input changed during audit: {path}")


def required_sources(root, data):
    package = root / "scripts/testing/git_object_sdk"
    paths = [path for path in package.glob("*.py")]
    paths.extend(path for path in (package / "contracts").rglob("*") if path.is_file())
    resources = package / "test_resources"
    paths.extend(resources / relative for relative in TEST_RESOURCES)
    paths.extend(path for path in resources.rglob("*") if path.is_file())
    paths.extend(root / path for path in data["manifest17_after"])
    return {str(path.relative_to(root)): E.sha(safe_path(path)) for path in paths}


def validate_receipts(frame, root, values, data, sources):
    before, after = E.lock_packages(frame / "before.toml"), E.lock_packages(frame / "after.toml")
    baseline, generation, freeze = (values[name] for name in ("baseline.json", "generation.json", "freeze.json"))
    frame_id = baseline.get("frame_id")
    if not isinstance(frame_id, str) or not frame_id or any(value.get("frame_id") != frame_id for value in (generation, freeze)):
        raise ValueError("generation/baseline/freeze frame disagreement")
    if (baseline.get("schema") != "kle-sdk-baseline-v1" or baseline.get("baseline_id") != data["baseline_id"]
            or baseline.get("observation_kind") != "parent_assistant_tool_observation"
            or baseline.get("lock_sha256") != E.sha(frame / "before.toml")
            or baseline.get("package_count") != len(before) or len(before) != data["baseline_package_count"]
            or baseline.get("root_manifest_sha256") != data["manifest17_after"]["Cargo.toml"]):
        raise ValueError("sealed post-parent/phase1 baseline receipt mismatch")
    for name, ver in data["protected_parent_versions"].items():
        if sum(key[0] == name and key[1] == ver and key[2] == E.REGISTRY for key in before) != 1:
            raise ValueError(f"wrong post-parent baseline: {name}@{ver}")
    if freeze.get("schema") != "kle-sdk-freeze-v1" or freeze.get("source17") != data["manifest17_after"]:
        raise ValueError("source17 freeze/data disagreement")
    for relative, checksum in sources.items():
        if freeze.get("source_files", {}).get(relative) != checksum:
            raise ValueError(f"required source/code/evidence freeze missing/changed: {relative}")
    for relative, checksum in data["manifest17_after"].items():
        if sources.get(relative) != checksum:
            raise ValueError(f"frozen source17 differs from fixed data: {relative}")
    expected_controllers = {"controller/" + name for name in CONTROLLERS}
    if set(freeze.get("controller_files", {})) != expected_controllers:
        raise ValueError("current controller freeze set missing")
    for relative, checksum in freeze["controller_files"].items():
        if E.sha(safe_path(frame / relative)) != checksum:
            raise ValueError("current controller freeze changed")
    target = G.validate(generation, frame, root, data, contract.EXPECTED_SHA256,
                        freeze, values["sdk-pin-selection.json"])
    toolchain = generation.get("toolchain")
    E.version(toolchain)
    if toolchain.count(".") != 2:
        raise ValueError("generation toolchain must be an exact release")
    metadata = values["metadata.json"]
    if metadata.get("workspace_root") != str(root.resolve()):
        raise ValueError("metadata workspace root differs from generating frame")
    return before, after, target


def run(frame, report="audit.json", root=ROOT):
    frame = safe_path(frame, directory=True)
    if not isinstance(report, str) or Path(report).name != report or report in INPUTS or not report.endswith(".json"):
        raise ValueError("report must be a new frame-local non-input JSON basename")
    destination = frame / report
    if destination.exists() or destination.is_symlink():
        raise ValueError("report already exists or aliases a protected input")
    package = root / "scripts/testing/git_object_sdk"
    if frame.is_relative_to(root.resolve()) and not frame.is_relative_to((root / "tmp/acceptance").resolve()):
        raise ValueError("in-repository frame must be dedicated tmp/acceptance scratch")
    if frame.is_relative_to(package.resolve()):
        raise ValueError("frame cannot be inside source/contract package")
    data = contract.load_contract()
    sources = required_sources(root, data)
    paths = [frame / name for name in INPUTS]
    paths.extend(root / name for name in sources)
    paths.extend(frame / "controller" / name for name in CONTROLLERS)
    fingerprints = snapshot(paths)
    errors, unknown, target = [], [], None
    try:
        values = {name: E.read_json(frame / name) for name in INPUTS if name.endswith(".json")}
        before, after, target = validate_receipts(frame, root, values, data, sources)
        unknown.extend(E.registry(data, package / "contracts"))
        unknown.extend(audit_core.validate(values["metadata-full.json"], values["metadata.json"], before, after, data, root,
                                          target, G.cfg_facts((frame / G.CFG_OUTPUT).read_text())))
    except (OSError, ValueError, TypeError, KeyError, tomllib.TOMLDecodeError, E.tarfile.TarError) as exc:
        errors.append(str(exc))
    unchanged(fingerprints)
    try:
        G.distinct_graphs(frame)
    except ValueError as exc:
        if str(exc) not in errors:
            errors.append(str(exc))
    result = {"schema": "kle-sdk-audit-result-v1", "ok": not errors and not unknown,
              "status": "fail" if errors else "pending" if unknown else "pass", "errors": errors,
              "unknown_msrv": sorted(set(unknown)), "contract_id": data["id"], "target": target,
              "input_sha256": fingerprints,
              "scope": "saved-input structural audit; not generation authenticity/build/runtime/publication proof"}
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL | getattr(os, "O_NOFOLLOW", 0)
    with os.fdopen(os.open(destination, flags, 0o600), "w", encoding="utf-8") as stream:
        json.dump(result, stream, indent=2, sort_keys=True)
        stream.write("\n")
    unchanged(fingerprints)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--frame", required=True)
    parser.add_argument("--report", default="audit.json")
    args = parser.parse_args()
    try:
        result = run(Path(args.frame), args.report)
    except (OSError, ValueError, TypeError, KeyError) as exc:
        print(str(exc), file=sys.stderr)
        raise SystemExit(1) from exc
    raise SystemExit(0 if result["ok"] else 1)


if __name__ == "__main__":
    main()
