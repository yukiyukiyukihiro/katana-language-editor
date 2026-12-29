"""Package-local saved fixtures and source-freeze rejection units."""
import hashlib
import json
from pathlib import Path
import unittest

from .prefixedsupport.retained_controls import generation_bytes
from . import audit as A, evidence as E, test_audit as old


class PortableResourcesTests(unittest.TestCase):
    def setUp(self):
        self.fixture = old.FixedSdkAuditTests(methodName="test_fixed_saved_input_control_passes_without_running_sdk")
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
        self.root, self.frame, self.data = self.fixture.root, self.fixture.frame, self.fixture.data

    def test_portable_resources_all_in_required_sources(self):
        sources = A.required_sources(self.root, self.data)
        package = self.root / "scripts/testing/git_object_sdk/test_resources"
        provenance = E.read_json(package / "provenance.json")["resources"]
        for relative in A.TEST_RESOURCES:
            path = package / relative
            with self.subTest(resource=relative):
                self.assertEqual(sources[str(path.relative_to(self.root))], E.sha(path))
                if relative in provenance:
                    raw = generation_bytes(path) if relative == "v2-negative-control/generation.py" else path.read_bytes()
                    self.assertEqual(hashlib.sha256(raw).hexdigest(), provenance[relative]["sha256"])

    def test_portable_resources_each_missing_rejected(self):
        package = self.root / "scripts/testing/git_object_sdk/test_resources"
        for relative in A.TEST_RESOURCES:
            path = package / relative
            before = path.read_bytes()
            try:
                path.unlink()
                with self.subTest(resource=relative), self.assertRaisesRegex(ValueError, "missing regular input"):
                    A.run(self.frame, root=self.root)
            finally:
                path.write_bytes(before)

    def test_portable_resources_each_changed_rejected(self):
        package = self.root / "scripts/testing/git_object_sdk/test_resources"
        for index, relative in enumerate(A.TEST_RESOURCES):
            path = package / relative
            before = path.read_bytes()
            try:
                path.write_bytes(before + b"\n")
                result = A.run(self.frame, report=f"changed-{index}.json", root=self.root)
                with self.subTest(resource=relative):
                    self.assertFalse(result["ok"])
                    self.assertTrue(any("required source/code/evidence freeze missing/changed" in e for e in result["errors"]), result)
            finally:
                path.write_bytes(before)

    def test_portable_resources_each_freeze_entry_omitted_rejected(self):
        original = (self.frame / "freeze.json").read_bytes()
        for index, relative in enumerate(A.TEST_RESOURCES):
            freeze = json.loads(original)
            del freeze["source_files"]["scripts/testing/git_object_sdk/test_resources/" + relative]
            (self.frame / "freeze.json").write_text(json.dumps(freeze))
            result = A.run(self.frame, report=f"omitted-{index}.json", root=self.root)
            with self.subTest(resource=relative):
                self.assertFalse(result["ok"])
                self.assertTrue(any("required source/code/evidence freeze missing/changed" in e for e in result["errors"]), result)
