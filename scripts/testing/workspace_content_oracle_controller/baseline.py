"""Only these reviewed legacy bytes may be used as generation templates."""

import ast
import hashlib
from pathlib import Path

from workspace_content_oracle_producer.common import ROOT, file_sha

LEGACY = ROOT / "tmp/acceptance/source-auth-clippy-types-gates-20261022"
MEASURE = ROOT / "tmp/acceptance/resource-monitor-phase-20261021/measure.py"
HASHES = {
    "run.sh": "4c6450996e48c4ac3cedbbd03547e49cac0a743bf3e926b1087cd77322086afb",
    "prepare.sh": "a4abe9b91f16b674e8256159971f598734c881241e2eb5e9b7955d5b7cb6ae9a",
    "phase.sh": "a31a810155332a21afb9df9f2378c5e5fd0e0dd38dab5ee397bde54a6185c0ec",
    "stages.sh": "cfbd7dc5265daa7a0afdbd8fc0ce0efc41225c247dc6135c10242e0055feddc2",
    "launch.sh": "b10068dc449d8768cb65d324ff67f80a1a341e37175b1fff8b12d3709387304e",
}
MEASURE_HASH = "4b377c38a8fd70f84c40390f32c4f96a70608e55a995b511053af87d9ab7d337"


def pinned_templates():
    directory = Path(__file__).parent / "fixtures"
    result = {}
    for name, expected in HASHES.items():
        parts = 2 if name == "run.sh" else 1
        data = b"".join((directory / f"{name}.{index}.txt").read_text("utf-8").encode("utf-8")
                        for index in range(1, parts + 1))
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError(f"versioned render fixture differs from pinned bytes: {name}")
        result[name] = data.decode("utf-8")
    return result


def trusted_templates():
    result = pinned_templates()
    for name, expected in HASHES.items():
        path = LEGACY / name
        if path.is_symlink() or file_sha(path) != expected:
            raise ValueError(f"legacy template baseline mismatch: {name}")
    if MEASURE.is_symlink() or file_sha(MEASURE) != MEASURE_HASH:
        raise ValueError("measurement helper baseline mismatch")
    assignments = [node for node in ast.walk(ast.parse(MEASURE.read_text("utf-8")))
                   if isinstance(node, ast.Assign) and any(
                       isinstance(target, ast.Name) and target.id == "ROOT" for target in node.targets)]
    if (len(assignments) != 1 or not isinstance(assignments[0].value, ast.Call)
            or len(assignments[0].value.args) != 1
            or not isinstance(assignments[0].value.args[0], ast.Constant)
            or assignments[0].value.args[0].value != str(ROOT)):
        raise ValueError("reviewed measurement backend binds another checkout; generation refused")
    return result


def patch_exact(text, old, new, count=1):
    if text.count(old) != count:
        raise ValueError(f"template anchor count differs: {old!r}")
    return text.replace(old, new)
