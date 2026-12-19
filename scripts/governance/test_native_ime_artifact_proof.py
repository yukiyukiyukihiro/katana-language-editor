"""Unit tests for the native IME artifact and platform provenance proof."""

import hashlib
import io
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "testing"))

from d2_native.source import packed
from native_ime_artifact_proof import MEMBERS, artifact_for, artifact_name, platform_record


RUN_ID = 9001
ATTEMPT = 2
CHECKOUT_SHA = "a" * 40
PLATFORM = "macos"
RUNNER_NAME = "KLE Native IME macOS"


def archive(member_bytes=None, paths=None):
    values = member_bytes or {name: f"{name}\n".encode() for name in MEMBERS.values()}
    names = paths or list(values)
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as result:
        for name, value in zip(names, values.values()):
            result.writestr(name, value)
    return output.getvalue(), values


def runner_fixture(runner_name=RUNNER_NAME, overrides=None):
    values = {name: f"{name}\n".encode() for name in MEMBERS.values()}
    values[MEMBERS["kuc_artifact_sha256"]] = packed({"run": {"runner_id": runner_name}})
    values[MEMBERS["kuc_expectations_sha256"]] = packed({"runner_id": runner_name})
    values.update(overrides or {})
    raw, values = archive(values)
    digests = {key: hashlib.sha256(values[name]).hexdigest() for key, name in MEMBERS.items()}
    marker = packed(dict(schema="kle-native-ime-platform-provenance-v1", platform=PLATFORM,
                         checkout_sha=CHECKOUT_SHA, run_id=str(RUN_ID), attempt=str(ATTEMPT),
                         files=digests)).decode("ascii")
    artifact = {"id": 7001, "name": artifact_name(RUN_ID, ATTEMPT, PLATFORM),
                "expired": False, "size_in_bytes": len(raw),
                "digest": "sha256:" + hashlib.sha256(raw).hexdigest(),
                "workflow_run": {"id": RUN_ID, "head_sha": CHECKOUT_SHA}}
    return raw, artifact, marker, values


class NativeImeArtifactProofTests(unittest.TestCase):
    def test_valid_zip_binds_exact_members_and_canonical_marker(self):
        raw, artifact, marker, values = runner_fixture()
        with tempfile.TemporaryDirectory() as directory:
            zip_path = Path(directory) / "native-ime.zip"
            zip_path.write_bytes(raw)
            files, digests = platform_record(zip_path.read_bytes(), artifact, marker,
                                            platform=PLATFORM, checkout_sha=CHECKOUT_SHA,
                                            run_id=RUN_ID, attempt=ATTEMPT, runner_name=RUNNER_NAME)
        self.assertEqual(files, values)
        self.assertEqual(set(digests), set(MEMBERS))
        self.assertEqual(artifact_name(RUN_ID, ATTEMPT, PLATFORM),
                         "kle-native-ime-9001-2-macos")

    def test_rejects_swapped_bytes_or_provenance_identity(self):
        raw, artifact, marker, values = runner_fixture()
        swapped = dict(values)
        first, second = list(MEMBERS.values())[:2]
        swapped[first], swapped[second] = swapped[second], swapped[first]
        swapped_raw, _ = archive(swapped)
        swapped_artifact = dict(artifact, size_in_bytes=len(swapped_raw),
                                digest="sha256:" + hashlib.sha256(swapped_raw).hexdigest())
        with self.assertRaises(ValueError):
            platform_record(swapped_raw, swapped_artifact, marker, platform=PLATFORM,
                            checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT,
                            runner_name=RUNNER_NAME)
        digests = {key: hashlib.sha256(values[name]).hexdigest() for key, name in MEMBERS.items()}
        bad_marker = packed(dict(schema="kle-native-ime-platform-provenance-v1", platform=PLATFORM,
                                 checkout_sha=CHECKOUT_SHA, run_id=str(RUN_ID), attempt=str(ATTEMPT),
                                 files={**digests, "png_sha256": "0" * 64})).decode("ascii")
        with self.assertRaises(ValueError):
            platform_record(raw, artifact, bad_marker, platform=PLATFORM,
                            checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT,
                            runner_name=RUNNER_NAME)
        for checkout, attempt in (("b" * 40, ATTEMPT), (CHECKOUT_SHA, ATTEMPT + 1)):
            with self.subTest(checkout=checkout, attempt=attempt), self.assertRaises(ValueError):
                platform_record(raw, artifact, marker, platform=PLATFORM,
                                checkout_sha=checkout, run_id=RUN_ID, attempt=attempt,
                                runner_name=RUNNER_NAME)

    def test_rejects_member_paths_and_archive_digest_changes(self):
        raw, artifact, marker, values = runner_fixture()
        paths = list(MEMBERS.values())
        paths[-1] = "moved/native-frame.manifest.json"
        moved, _ = archive(values, paths)
        moved_artifact = dict(artifact, size_in_bytes=len(moved),
                              digest="sha256:" + hashlib.sha256(moved).hexdigest())
        with self.assertRaises(ValueError):
            platform_record(moved, moved_artifact, marker, platform=PLATFORM,
                            checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT,
                            runner_name=RUNNER_NAME)
        bad = dict(artifact, digest="sha256:" + "0" * 64)
        with self.assertRaises(ValueError):
            platform_record(raw, bad, marker, platform=PLATFORM, checkout_sha=CHECKOUT_SHA,
                            run_id=RUN_ID, attempt=ATTEMPT, runner_name=RUNNER_NAME)

    def test_rejects_freshly_recomputed_wrong_runner(self):
        raw, artifact, marker, _ = runner_fixture("Wrong runner")
        with self.assertRaisesRegex(ValueError, "runner name mismatch"):
            platform_record(raw, artifact, marker, platform=PLATFORM,
                            checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT,
                            runner_name=RUNNER_NAME)

    def test_rejects_missing_malformed_or_duplicate_runner_json(self):
        for artifact_json, expectations_json in (
                (b'{"run":{}}', b'{"runner_id":"%s"}' % RUNNER_NAME.encode()),
                (b'{"run":{"runner_id":7}}', b'{"runner_id":"%s"}' % RUNNER_NAME.encode()),
                (b'{"run":{"runner_id":"%s"}}' % RUNNER_NAME.encode(), b'null'),
                (b'{"run":{"runner_id":"%s","runner_id":"%s"}}' %
                 (RUNNER_NAME.encode(), RUNNER_NAME.encode()),
                 b'{"runner_id":"%s"}' % RUNNER_NAME.encode()),
        ):
            with self.subTest(artifact_json=artifact_json, expectations_json=expectations_json):
                raw, artifact, marker, _ = runner_fixture(overrides={
                    MEMBERS["kuc_artifact_sha256"]: artifact_json,
                    MEMBERS["kuc_expectations_sha256"]: expectations_json,
                })
                with self.assertRaises(ValueError):
                    platform_record(raw, artifact, marker, platform=PLATFORM,
                                    checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT,
                                    runner_name=RUNNER_NAME)

    def test_artifact_for_requires_unique_fresh_bounded_run_bound_id(self):
        _, artifact, _, _ = runner_fixture()
        self.assertIs(artifact_for([artifact], artifact["name"], 7001, RUN_ID, CHECKOUT_SHA),
                      artifact)
        for change in ({"id": 7002}, {"expired": True}, {"size_in_bytes": 64 * 1024 * 1024 + 1},
                       {"workflow_run": {"id": RUN_ID + 1, "head_sha": CHECKOUT_SHA}},
                       {"workflow_run": {"id": RUN_ID, "head_sha": "b" * 40}}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                artifact_for([{**artifact, **change}], artifact["name"], 7001, RUN_ID, CHECKOUT_SHA)
        with self.assertRaises(ValueError):
            artifact_for([artifact, dict(artifact, id=7002)], artifact["name"], 7001,
                         RUN_ID, CHECKOUT_SHA)


if __name__ == "__main__":
    unittest.main()
