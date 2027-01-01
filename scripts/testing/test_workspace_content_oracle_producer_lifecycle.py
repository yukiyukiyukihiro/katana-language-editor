"""Unit scratch only: close children first; retain failures, never release evidence."""

import shutil
import unittest

from workspace_content_oracle_producer.common import OUTPUT, write_json

FRAME_LIMIT = 2 * 1024 * 1024
TOTAL_LIMIT = 128 * 1024 * 1024


def scratch_bytes():
    paths = list(OUTPUT.glob("frame-unit-*")) + [OUTPUT / "unit-probes"]
    return sum(path.stat().st_size for root in paths for path in root.rglob("*")
               if path.is_file() and not path.is_symlink())


def reserve_fixture():
    if scratch_bytes() + FRAME_LIMIT > TOTAL_LIMIT:
        raise RuntimeError("unit scratch quota 128 MiB reached; retained evidence not deleted")


def close_fixture(case, frame):
    if frame.parent != OUTPUT or frame.resolve() != frame or not frame.name.startswith("frame-unit-"):
        raise ValueError("refusing cleanup outside this test's allocated canonical frame")
    result = case._outcome.result
    failed = any(test.id().startswith(case.id()) for test, _ in result.failures + result.errors)
    files = [path for path in frame.iterdir() if path.is_file() and not path.is_symlink()]
    size = sum(path.stat().st_size for path in files)
    write_json(frame / "unit-lifecycle.json", dict(unit_fixture_only=True, release_evidence=False,
        failed=failed, retained=failed or size > FRAME_LIMIT,
        frame_limit_bytes=FRAME_LIMIT, total_limit_bytes=TOTAL_LIMIT))
    if size > FRAME_LIMIT:
        raise RuntimeError("unit frame exceeded 2 MiB; retained, no automatic eviction")
    if failed:
        return
    archive = OUTPUT / "unit-probes" / frame.name
    reserve_fixture()
    archive.mkdir(parents=True)
    for path in files + [frame / "unit-lifecycle.json"]:
        if path.suffix in (".stdout", ".stderr", ".log", ".xtrace", ".json") and path.name != "generation.json":
            shutil.copyfile(path, archive / path.name)
    shutil.rmtree(frame)


class LifecycleUnits(unittest.TestCase):
    def test_success_cleanup_runs_after_child_cleanup_and_archives_only_unit_diagnostics(self):
        from test_workspace_content_oracle_producer_support import frame_fixture
        frames = []
        class Probe(unittest.TestCase):
            def runTest(inner):
                frame, _ = frame_fixture(inner)
                frames.append(frame)
                inner.addCleanup(lambda: (frame / "closed.stdout").write_bytes(b"closed\n"))
        result = unittest.TestResult()
        Probe().run(result)
        self.assertTrue(result.wasSuccessful(), result.errors)
        self.assertFalse(frames[0].exists())
        self.assertEqual((OUTPUT / "unit-probes" / frames[0].name / "closed.stdout").read_bytes(), b"closed\n")

    def test_failure_is_retained_as_unit_only_not_release_evidence(self):
        from test_workspace_content_oracle_producer_support import frame_fixture
        from workspace_content_oracle_producer.common import decode
        frames = []
        class Probe(unittest.TestCase):
            def runTest(inner):
                frame, _ = frame_fixture(inner)
                frames.append(frame)
                inner.fail("intentional UNIT retention probe")
        result = unittest.TestResult()
        Probe().run(result)
        self.assertEqual(len(result.failures), 1)
        self.assertTrue(frames[0].is_dir())
        lifecycle = decode((frames[0] / "unit-lifecycle.json").read_bytes())
        self.assertTrue(lifecycle["retained"])
        self.assertFalse(lifecycle["release_evidence"])

    def test_raw_json_never_grants_stage_signal_authority(self):
        from workspace_content_oracle_controller.direct import recover_registered
        from workspace_content_oracle_controller.registry import observe_registered_group
        forged = dict(controller=dict(pid=1), stage=dict(pid=1, pgid=1), timer=dict(identity=dict(pid=1)))
        self.assertFalse(recover_registered(None, forged, 0)["cleanup_complete"])
        with self.assertRaisesRegex(ValueError, "in-memory"):
            observe_registered_group(forged, 0)
