"""Same actual job/step marker binds fixed two exact logs and child digests."""

from .contract import require, strict_json
from .job_logs import STAMP
from .native_cases import CASES, MANIFEST_SHA256
from .source import packed

MARKER = "KLE_D3_NATIVE_CASES_V4="
PYTHON_PROOF = ("native_cases.py", "app_contract.py", "case_replay.py", "case_lease.py",
                "case_receipts.py", "case_execution.py", "case_proof.py", "process.py", "execution.py",
                "replay.py", "lease.py", "receipt.py", "receipt_shapes.py", "output.py", "units.py",
                "compile_context.py", "supplement_policy.py", "docs.py", "runtime.py", "verification.py",
                "github.py", "github_io.py", "github_metadata.py", "artifacts.py", "job_logs.py", "workflow_proof.py",
                "case_artifacts.py", "app-python-units.json", "python-units.json", "extra-python-units.json",
                "base25.json", "supplements.json", "docs2.json", "target_metadata.py", "cli.py")
RUST_PROOF = ("window.rs", "native_copy.rs", *("native_copy/" + n + ".rs" for n in
              ("ax", "diagnostics", "evidence", "fixture", "frame", "grant", "grant_fs", "input",
               "observation", "receipt", "rounds", "snapshot")))
PROOF_FILES = (
    "scripts/testing/d2_native_acceptance.py", "tools/kle-storybook/Cargo.toml", "Cargo.lock",
    "tools/kle-storybook/src/main.rs",
    *("scripts/testing/d2_native/" + n for n in PYTHON_PROOF),
    *("tools/kle-storybook/src/window/" + n for n in RUST_PROOF if n != "window.rs"),
    "tools/kle-storybook/src/window.rs",
    *("tools/kle-storybook/tests/workspace_projection_candidate/" + n + ".rs" for n in
      ("native_clipboard", "native_copy", "native_frames", "native_lock", "native_paths", "native_policy",
       "native_runtime", "positive")),
    "tools/kle-storybook/tests/workspace_projection_candidate.rs",
)


def marker_value(receipt):
    rows = receipt["native_cases"]
    require(len(rows) == 2 and [r["case_id"] for r in rows] == ["L", "A"], "incomplete native log marker")
    records = {row["label"]: row for row in receipt["records"]}
    cases = []
    for case, row in zip(CASES, rows):
        evidence = {k: row[k] for k in ("case_id", "session_token", "child_path", "child_sha256")}
        evidence["raw_sha256"] = records[case["label"]]["raw_sha256"]
        cases.append(evidence)
    return dict(schema="kle.d3.native-cases.log.v1", checkout_sha=receipt["checkout_sha"],
                run_id=receipt["run_id"], run_attempt=receipt["run_attempt"],
                source_sha256=receipt["source_sha256"], native_case_manifest_sha256=MANIFEST_SHA256, cases=cases)


def extract(raw, code, job_name, receipt):
    require(type(code) is int and code == 0, "actual job log failed")
    found = []
    for index, line in enumerate(raw.decode("utf-8", errors="strict").splitlines()):
        columns = (line.removeprefix("\ufeff") if index == 0 else line).split("\t", 2)
        require(len(columns) == 3 and columns[0] == job_name, "wrong actual native log job")
        payload = columns[2].removeprefix("\ufeff") if index == 0 else columns[2]
        stamp = STAMP.fullmatch(payload)
        require(stamp is not None, "invalid native log timestamp")
        body = stamp[1].removeprefix("\ufeff") if index == 0 else stamp[1]
        require("\ufeff" not in body, "invalid native log BOM")
        if MARKER in body:
            require(columns[1] == "native-execution" and body.startswith(MARKER), "wrong native marker step")
            encoded = body[len(MARKER):]
            value = strict_json(encoded)
            require(packed(value).decode("ascii") == encoded, "noncanonical native marker")
            found.append(value)
    require(packed(found) == packed([marker_value(receipt)]), "missing/duplicate/stale native cases log")


def validate_workflow(raw):
    text = raw.decode("utf-8", errors="strict")
    for literal in ("  workflow_call:", "    name: D2 Native Copy\n", "    runs-on: macos-latest\n",
                    "cargo test --workspace --all-targets --all-features --locked --no-run",
                    'python3 scripts/testing/d2_native_acceptance.py native --jobs 1 --receipt ',
                    'python3 scripts/testing/d2_native_acceptance.py verify-receipt --receipt ',
                    ' --in-job', '${{ runner.temp }}/kle-d2-native-evidence/evidence/'):
        require(text.count(literal) == 1, "v4 workflow source contract drift")
    require(text.index("--no-run") < text.index("        id: native-execution") <
            text.index("        id: native-verification") < text.index("Upload verified native evidence"),
            "v4 workflow step order drift")
    lines = text.splitlines()
    starts = [index for index, line in enumerate(lines) if line == "      - name: native-execution"]
    require(len(starts) == 1, "canonical native step missing or duplicated")
    start = starts[0]
    end = next((index for index in range(start + 1, len(lines)) if lines[index].startswith("      - name:")), len(lines))
    block = lines[start:end]
    require(block[:2] == ["      - name: native-execution", "        id: native-execution"] and
            "        run: |" in block, "native command moved outside the fixed step run block")
    run_at = block.index("        run: |")
    command_lines = []
    for line in block[run_at + 1:]:
        if line and not line.startswith("          "):
            break
        command_lines.append(line[10:] if line.startswith("          ") else "")
    while command_lines and command_lines[-1] == "":
        command_lines.pop()
    expected = ["set -euo pipefail", 'test "$(git rev-parse HEAD)" = "$KLE_D2_NATIVE_EXPECTED_SHA"',
                'python3 scripts/testing/d2_native_acceptance.py native --jobs 1 --receipt "${{ runner.temp }}/kle-d2-native-evidence/receipt.json"']
    require(command_lines == expected, "native run block is not the canonical executed command")
