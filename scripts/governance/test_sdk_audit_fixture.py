"""合成監査用の複製と、全ディレクトリを複製した場合の入力集合を比較する。"""

from pathlib import Path
import shutil
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/testing"))

from git_object_sdk import audit, contract
from git_object_sdk.prefixedsupport.audit_fixture_build import copy_audit_package
from git_object_sdk.prefixedsupport.normal_entry_fixtures import authenticated_manifest17


class AuditFixtureTests(unittest.TestCase):
    def test_disk_fixture_keeps_every_frozen_input_and_digest(self):
        package = Path("scripts/testing/git_object_sdk")
        data = contract.load_contract()
        with tempfile.TemporaryDirectory() as directory:
            full = Path(directory).resolve() / "full"
            fixture = full.with_name("fixture")
            shutil.copytree(ROOT / package, full / package, copy_function=shutil.copyfile)
            # 同名のディレクトリでも、監査対象以下のファイルなら必須。
            nested = package / "test_resources/prefixedsupport/input"
            (full / nested).parent.mkdir(parents=True)
            (full / nested).write_bytes(b"frozen")
            copy_audit_package(full / package, fixture / package)
            for name, raw in authenticated_manifest17().items():
                for root in (full, fixture):
                    (root / name).parent.mkdir(parents=True, exist_ok=True)
                    (root / name).write_bytes(raw)
            expected = audit.required_sources(full, data)
            self.assertIn(nested.as_posix(), expected)
            self.assertEqual(audit.required_sources(fixture, data), expected)
            self.assertFalse((fixture / package / "prefixedsupport").exists())
            (fixture / nested).write_bytes(b"edited")
            self.assertNotEqual(audit.required_sources(fixture, data), expected)
