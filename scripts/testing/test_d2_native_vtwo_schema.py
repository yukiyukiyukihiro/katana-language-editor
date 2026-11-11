"""Pure exact-schema, no-IO admission, and source size constraints."""

import ast
from pathlib import Path
import tempfile
import unittest

from d2_native.compile_context import validate as validate_compile
from d2_native.contract import JOB, STEPS, strict_json
from d2_native.process import execution
from d2_native.receipt import native_policy
from d2_native.receipt_shapes import FIELDS, SCHEMA, current_source, docs_result, record
from d2_native.source import PREFIXES, digest, packed, snapshot
from d2_native.test_support import frame_fixture
from d2_native.vtwo_test_support import CHECKOUT, SOURCES, provenance_fixture


class ReceiptSchemaTests(unittest.TestCase):
    def test_source_and_receipt_unknown_keys_rejected(self):
        value = dict.fromkeys(FIELDS)
        value.update(schema=SCHEMA, checkout_sha=CHECKOUT, source_manifest=SOURCES,
                     source_sha256=digest(packed(SOURCES)))
        current_source(value, CHECKOUT, SOURCES)
        value["unknown"] = 1
        with self.assertRaises(ValueError):
            current_source(value, CHECKOUT, SOURCES)

    def test_process_record_unknown_fields_and_bool_exit(self):
        args = execution("root", 1)
        value = dict(label="root", argv=args, exit_code=0, raw_path="raw/root.log", raw_sha256="c" * 64)
        record(value, "root", args)
        for change in ({"exit_code": True}, {"extra": 1}, {"argv": ["arbitrary"]}):
            with self.assertRaises(ValueError):
                record(dict(value, **change), "root", args)

    def test_compile_and_doc_boolean_integer_distinction(self):
        context = dict(host_os="Linux", all_features=True, cross_target=False)
        for change in ({"all_features": 1}, {"cross_target": 0}, {"extra": 1}):
            with self.assertRaises(ValueError):
                validate_compile(dict(context, **change), context)
        value = dict(executed=1, required_ids=[], listed_ids=[], passed_ids=[])
        with self.assertRaises(ValueError):
            docs_result(value, set(), set(), set(), True)

    def test_in_job_provenance_without_remote_log(self):
        provenance = provenance_fixture()
        value = dict(mode="native", run_id=123, run_attempt=2, jobs=1, runner_os="macOS",
                     runner_environment="github-hosted", job=JOB, steps=list(STEPS), frames=frame_fixture(),
                     checkout_provenance=provenance, checkout_sha=CHECKOUT, github_sha=CHECKOUT,
                     source_sha256=provenance["source_sha256"])
        native_policy(value, provenance)
        with self.assertRaises(ValueError):
            native_policy(value, None)

    def test_source_file_and_function_limits(self):
        directory = Path(__file__).parent
        paths = list((directory / "d2_native").glob("*.py")) + list(directory.glob("test_d2_native*.py"))
        paths += [directory / "d2_native_acceptance.py", directory / "d2_checkout_provenance.py"]
        errors = []
        for path in paths:
            raw = path.read_text(encoding="utf-8")
            if len(raw.splitlines()) > 200:
                errors.append(f"{path.name}: file {len(raw.splitlines())}")
            for node in ast.walk(ast.parse(raw)):
                if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and node.end_lineno - node.lineno + 1 > 30:
                    errors.append(f"{path.name}:{node.name}: {node.end_lineno - node.lineno + 1}")
        self.assertEqual(errors, [])

    def test_candidate_policy_and_unit_domains(self):
        directory = Path(__file__).parent
        original = strict_json((directory / "d2_native/python-units.json").read_bytes())
        extra = strict_json((directory / "d2_native/extra-python-units.json").read_bytes())
        policy = strict_json((directory / "runner_platform/policy.json").read_bytes())["sources"]
        owners = [original] + extra["suites"]
        ids = {f"scripts/testing/{suite['module']}.py::{suite['class']}.{method}"
               for suite in owners for method in suite["methods"]}
        self.assertEqual(len(original["methods"]), 38)
        self.assertTrue(ids <= set(policy))
        for source in ids:
            self.assertEqual(policy[source]["classification"], "P")
            self.assertEqual(policy[source]["required_os"], ["linux", "macos", "windows"])

    def test_projection_child_updates_current_closure(self):
        candidate = Path(__file__).resolve().parents[3]
        with tempfile.TemporaryDirectory(prefix="source-closure-unit-", dir=candidate) as directory:
            root = Path(directory)
            for prefix in PREFIXES:
                (root / prefix).mkdir(parents=True)
            (root / "Cargo.lock").write_bytes(b"synthetic lock\n")
            relative = "tools/kle-storybook-host/src/projection.rs"
            projection = root / relative
            projection.parent.mkdir(parents=True)
            projection.write_bytes(b"synthetic original projection\n")
            before = snapshot(root)
            projection.write_bytes(b"synthetic lease delegation\n")
            child = projection.parent / "projection/lease.rs"
            child.parent.mkdir()
            child.write_bytes(b"synthetic delivery lease child\n")
            after = snapshot(root)
            self.assertNotEqual(before[relative], after[relative])
            self.assertEqual(after[relative], digest(projection.read_bytes()))
            self.assertEqual(after[child.relative_to(root).as_posix()], digest(child.read_bytes()))
