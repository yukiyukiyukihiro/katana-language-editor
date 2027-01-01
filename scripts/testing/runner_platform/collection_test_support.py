"""Explicitly reviewed tiny tempFS fixtures, never production admission."""

import os
from pathlib import Path
import secrets
import shutil
import sys
import tempfile
import time

from workspace_content_oracle_process import LeafCleanupError

from .collection_admission import manifest
from .collection_contract import ADMISSION, POLICY, exclusive_json, host_os
from .common import InventoryError, packed
from .inventory import build_inventory, plan_native
from .native import collect_native, launch_child, _launch_prepared
from .collection_prepared import _prepare
from .collection_readiness_observation import observed_process

SAMPLE = '''import unittest
from pathlib import Path
MARKER = Path(__file__).parents[2] / 'body-marker'
class Sample(unittest.TestCase):
 def setUp(self): MARKER.touch()
 def tearDown(self): MARKER.touch()
 def test_one(self): MARKER.touch()
'''

MAIN = '''import unittest
from pathlib import Path
from runner_platform.reporter import run_main_suite
MARKER = Path(__file__).parents[2] / 'body-marker'
class ControllerIPC:
 def test_one(self): MARKER.touch()
if __name__ == '__main__':
 from workspace_content_oracle_producer.platforms import require_controller_platform
 require_controller_platform()
 class LocalControllerIPC(ControllerIPC, unittest.TestCase): pass
 run_main_suite()
'''


class CollectionFixture:
    def fixture_files(self, source):
        return (path for path in source.iterdir()
                if path.suffix in {".py", ".json"} and path.name != "collection-admission.json")

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="kle-collection-")
        self.retained_error = None
        self.expected_archive_rejection = None
        self.root = Path(self.temp.name).resolve()
        self.testing = self.root / "scripts/testing"
        self.testing.mkdir(parents=True)
        source = Path(__file__).parent
        target = self.testing / "runner_platform"
        target.mkdir()
        for path in self.fixture_files(source):
            shutil.copyfile(path, target / path.name)
        (self.root / ".gitignore").write_text("tmp\n", encoding="utf-8")
        self.write("test_sample.py", SAMPLE)
        self.addCleanup(self.cleanup_workspace)
        self.addCleanup(self.archive)

    def archive(self):
        destination = os.environ.get("KLE_COLLECTION_TEST_EVIDENCE")
        if not destination:
            return
        target = Path(destination) / self.id()
        target.mkdir(parents=True, exist_ok=False)
        try:
            snapshot = manifest(self.root)
        except InventoryError as error:
            if str(error) != self.expected_archive_rejection:
                raise
            exclusive_json(target / "fixture-manifest-rejected.json",
                           dict(kind="expected_fixture_rejection", detail=str(error)))
        else:
            if self.expected_archive_rejection is not None:
                raise AssertionError("negative fixture no longer rejects manifest collection")
            (target / "fixture-manifest.json").write_bytes(packed(snapshot))
        transport = self.root / "tmp/acceptance"
        if transport.exists() and not transport.is_symlink():
            shutil.copytree(transport, target / "transport")

    def write(self, relative, source):
        path = self.testing / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source, encoding="utf-8")
        return path

    def reviewed(self, main=False):
        if main:
            self.write("test_workspace_content_oracle_controller_ipc.py", MAIN)
            self.write("workspace_content_oracle_producer/__init__.py", "")
            self.write("workspace_content_oracle_producer/platforms.py",
                       "import sys\ndef require_controller_platform():\n"
                       " if sys.platform != 'darwin': raise RuntimeError('native Mac required')\n")
        inventory = build_inventory(self.root)
        policy = {"schema_version": 1, "sources": {row["source_id"]: dict(
            classification="M" if row["collection_mode"] == "main_only" else "P",
            required_os=["macos"] if row["collection_mode"] == "main_only" else ["linux", "macos", "windows"],
            positive_os=["macos"] if row["collection_mode"] == "main_only" else ["linux", "macos", "windows"],
            negative_os=[], subtest_obligations=row["subtest_obligations"])
            for row in inventory["rows"]}}
        (self.root / POLICY).write_bytes(packed(policy))
        # この小fixtureの意図的なimport/constructor境界だけを、各testが明示承認する。
        document = dict(schema_version=1, kind="collection_admission",
                        review="dedicated tiny fixture reviewed in unit setup; never checkout admission",
                        files=[item for item in manifest(self.root) if item["path"] != ADMISSION])
        (self.root / ADMISSION).write_bytes(packed(document))
        inventory = build_inventory(self.root)
        return inventory, plan_native(inventory, policy, host_os())

    def collect(self, plan, name="result"):
        return self.protect_workspace(
            lambda: collect_native(self.root, plan, self.root / "tmp/acceptance" / name))

    def protect_workspace(self, action):
        try:
            return action()
        except LeafCleanupError as error:
            if not error.cleanup_complete:
                self.retained_error = error
                self.temp._finalizer.detach()
                error.retained_workspace = self.root
            raise

    def cleanup_workspace(self):
        if self.retained_error is None:
            self.temp.cleanup()

    def context(self, inventory, mode="discover", script=""):
        directory = self.root / "tmp/acceptance" / secrets.token_hex(8)
        directory.mkdir(parents=True)
        context = dict(schema_version=1, kind="collection_context", nonce=secrets.token_hex(32),
                       root=str(self.root), mode=mode, script=script,
                       output=str(directory / "observation.json"),
                       source_digest=inventory["source_digest"], host_os=host_os(), python=sys.version)
        path = directory / "context.json"
        exclusive_json(path, context)
        return path, context

    def launch(self, path, seconds=5):
        started = time.monotonic()
        self.last_launch = dict(started=started, deadline=started + seconds, seconds=seconds)
        return launch_child(path, self.last_launch["deadline"])

    def prepare_launch(self, path):
        return _prepare(path)

    def launch_prepared(self, prepared, seconds=5):
        started = time.monotonic()
        self.last_launch = dict(started=started, deadline=started + seconds, seconds=seconds)
        return _launch_prepared(prepared, self.last_launch["deadline"])

    def observed_process(self, action, expected, readiness=None):
        return observed_process(self, action, expected, readiness)

    def record_wait(self, process):
        directory = self.root / "tmp/acceptance"
        directory.mkdir(parents=True, exist_ok=True)
        exclusive_json(directory / ("wait-" + secrets.token_hex(8) + ".json"), dict(
            kind="dedicated_unit_wait_observation", pid=process.pid,
            returncode=process.returncode, repeated_wait=process.wait(timeout=0),
            pipes_closed={name: getattr(process, name).closed for name in ("stdin", "stdout", "stderr")}))


class DeadlineCollectionFixture(CollectionFixture):
    def fixture_files(self, source):
        # 実 bootstrap/child の import 閉包だけをコピーし、テスト支援コードは持ち込まない。
        return (source / name for name in (
            "__init__.py", "ast_inventory.py", "collection_admission.py",
            "collection_bootstrap.py", "collection_child.py", "collection_contract.py",
            "collection_safety.py", "collection_schema.json", "collection_validation.py",
            "common.py", "definition_paths.py", "import_resolution.py", "inventory.py", "main_entry.py",
            "reporter.py", "schema.json", "schema.py", "schema_rules.py", "sources.py", "subtests.py",
        ))
