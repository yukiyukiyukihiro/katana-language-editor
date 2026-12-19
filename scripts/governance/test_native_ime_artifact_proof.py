"""Unit tests for the native IME artifact and platform provenance proof."""

import hashlib
import io
import sys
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


def archive(member_bytes=None, paths=None):
    values = member_bytes or {name: f"{name}\n".encode() for name in MEMBERS.values()}
    names = paths or list(values)
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as result:
        for name, value in zip(names, values.values()):
            result.writestr(name, value)
    return output.getvalue(), values


def fixture():
    raw, values = archive()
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
        raw, artifact, marker, values = fixture()
        files, digests = platform_record(raw, artifact, marker, platform=PLATFORM,
                                         checkout_sha=CHECKOUT_SHA, run_id=RUN_ID,
                                         attempt=ATTEMPT)
        self.assertEqual(files, values)
        self.assertEqual(set(digests), set(MEMBERS))
        self.assertEqual(artifact_name(RUN_ID, ATTEMPT, PLATFORM),
                         "kle-native-ime-9001-2-macos")

    def test_rejects_swapped_bytes_or_provenance_identity(self):
        raw, artifact, marker, values = fixture()
        swapped = dict(values)
        first, second = list(MEMBERS.values())[:2]
        swapped[first], swapped[second] = swapped[second], swapped[first]
        swapped_raw, _ = archive(swapped)
        swapped_artifact = dict(artifact, digest="sha256:" + hashlib.sha256(swapped_raw).hexdigest())
        with self.assertRaises(ValueError):
            platform_record(swapped_raw, swapped_artifact, marker, platform=PLATFORM,
                            checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT)
        digests = {key: hashlib.sha256(values[name]).hexdigest() for key, name in MEMBERS.items()}
        bad_marker = packed(dict(schema="kle-native-ime-platform-provenance-v1", platform=PLATFORM,
                                 checkout_sha=CHECKOUT_SHA, run_id=str(RUN_ID), attempt=str(ATTEMPT),
                                 files={**digests, "png_sha256": "0" * 64})).decode("ascii")
        with self.assertRaises(ValueError):
            platform_record(raw, artifact, bad_marker, platform=PLATFORM,
                            checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT)
        for checkout, attempt in (("b" * 40, ATTEMPT), (CHECKOUT_SHA, ATTEMPT + 1)):
            with self.subTest(checkout=checkout, attempt=attempt), self.assertRaises(ValueError):
                platform_record(raw, artifact, marker, platform=PLATFORM,
                                checkout_sha=checkout, run_id=RUN_ID, attempt=attempt)

    def test_rejects_member_paths_and_archive_digest_changes(self):
        raw, artifact, marker, values = fixture()
        paths = list(MEMBERS.values())
        paths[-1] = "moved/native-frame.manifest.json"
        moved, _ = archive(values, paths)
        moved_artifact = dict(artifact, size_in_bytes=len(moved),
                              digest="sha256:" + hashlib.sha256(moved).hexdigest())
        with self.assertRaises(ValueError):
            platform_record(moved, moved_artifact, marker, platform=PLATFORM,
                            checkout_sha=CHECKOUT_SHA, run_id=RUN_ID, attempt=ATTEMPT)
        bad = dict(artifact, digest="sha256:" + "0" * 64)
        with self.assertRaises(ValueError):
            platform_record(raw, bad, marker, platform=PLATFORM, checkout_sha=CHECKOUT_SHA,
                            run_id=RUN_ID, attempt=ATTEMPT)

    def test_artifact_for_requires_unique_fresh_bounded_run_bound_id(self):
        _, artifact, _, _ = fixture()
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
