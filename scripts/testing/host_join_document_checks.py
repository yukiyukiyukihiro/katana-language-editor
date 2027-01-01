import json
from pathlib import Path
import tempfile
from unittest.mock import patch
import host_effect_join as join
import host_effect_collapse_document as collapse_document
import kle_host_workflow_producer as producer
from host_join_fixture import RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, COLLAPSE_FINGERPRINT, _json_bytes
from host_join_document import _collapse_document_profiles, _document_fixture


class DocumentChecks:
    def _check_collapse_document_supplement(self):
        supplement, files = _document_fixture()
        collapse_document.verify(_json_bytes(supplement), files)
        windows, windows_files = _document_fixture(r"\\?\C:\workspace", "\\")
        collapse_document.verify(_json_bytes(windows), windows_files)
        mutations = {
            "native-claim": (("input_origin",), "native"),
            "phase-swap": (("samples", 0, "sampled"), "after_frame"),
            "wrong-frame": (("samples", 1, "observation", "stamp", "frame_serial"), 71),
            "boolean-revision": (("samples", 2, "observation", "document", "active", "revision"), True),
            "wrong-directory": (("samples", 2, "observation", "document", "active", "path"), "/other/document.md"),
            "disk-replacement": (("samples", 2, "observation", "document", "second_md_bytes"), [99]),
            "invalid-byte": (("samples", 2, "observation", "document", "document_md_bytes"), [True]),
        }
        for label, (path, value) in mutations.items():
            with self.assertRaises(ValueError, msg=label):
                changed, _ = _document_fixture()
                container = changed
                for part in path[:-1]:
                    container = container[part]
                container[path[-1]] = value
                collapse_document.verify(_json_bytes(changed), files)
        settled = "evidence/collapse-settled.forwarding.json"
        frame = json.loads(files[settled])
        frame["pass_receipts"][0]["root_identity"] = "f" * 64
        with self.assertRaises(ValueError):
            collapse_document.verify(_json_bytes(supplement), {**files, settled: _json_bytes(frame)})
        frame = json.loads(files[settled])
        frame["host"]["after"]["selection_focus"] += 1
        with self.assertRaisesRegex(ValueError, "forwarding document projection"):
            collapse_document.verify(_json_bytes(supplement), {**files, settled: _json_bytes(frame)})
        index = json.loads(files[join.INDEX_PATH])
        index["schema"] = "kle.functional-deferred-tab-index.v5"
        with self.assertRaisesRegex(ValueError, "exact v2"):
            collapse_document.verify(_json_bytes(supplement), {**files, join.INDEX_PATH: _json_bytes(index)})
        with self.assertRaisesRegex(ValueError, "expected raw bytes"):
            collapse_document.verify(_json_bytes(supplement), {k: v for k, v in files.items() if k != settled})
        duplicate = _json_bytes(supplement).replace(b"{", b'{"purpose":"forged",', 1)
        with self.assertRaises(ValueError):
            collapse_document.verify(duplicate, files)

    def _check_capture_and_upload_namespaces(self):
        member = join.COLLAPSE_DOCUMENT_MEMBER
        fixture = _collapse_document_profiles(member)["linux"]["files"]
        raw = fixture.pop(member)
        with tempfile.TemporaryDirectory() as directory:
            for new_format in (False, True):
                output = Path(directory).resolve() / str(new_format)
                evidence = output / "evidence"
                evidence.mkdir(parents=True)
                capture = output.with_name(f"{output.name}-document")
                capture.mkdir()
                (capture / "collapse-document.json").write_bytes(raw)
                for name, body in fixture.items():
                    (output / name).write_bytes(body)
                for claim in producer._CAPTURE_CLAIMS:
                    (evidence / claim).touch()
                media = producer.captured_media(evidence)
                inputs = {**fixture, **media}
                upload = producer.stage_upload(output, inputs, collapse_document=new_format)
                actual = {item.relative_to(upload).as_posix(): item.read_bytes()
                          for item in upload.rglob("*") if item.is_file()}
                self.assertEqual(actual, {**fixture, **({member: raw} if new_format else {})})
                self.assertEqual({path.name for path in evidence.glob("*.claim")}, producer._CAPTURE_CLAIMS)
                with self.assertRaisesRegex(ValueError, "already exists"):
                    producer.stage_upload(output, inputs, collapse_document=new_format)
                (evidence / "foreign.claim").touch()
                with self.assertRaisesRegex(ValueError, "capture claim set"):
                    producer.captured_media(evidence)

    def _check_authenticated_collapse_document_archives(self):
        args = (RUN_ID, ATTEMPT, SHA, SOURCE_ARGS)
        expected = {"expected_leaf_id": "source-candidate:" + COLLAPSE_FINGERPRINT,
                    "expected_source_candidate_fingerprint": COLLAPSE_FINGERPRINT}
        member = "collapse-document-v1.json"
        profiles = _collapse_document_profiles(member)
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles) as auth,
              patch.object(join, "_run_diagnostic") as rust):
            with self.assertRaises(ValueError):
                join.collect_diagnostic_archives(*args, **expected)
            rust.assert_not_called()
            archives = join.collect_collapse_document_archives(*args, **expected)
            auth.assert_called_with(RUN_ID, ATTEMPT, SHA)
            self.assertEqual(tuple(archive.runner_profile for archive in archives), tuple(join.PROFILES))
            self.assertEqual(rust.call_count, 3)
            for call, archive in zip(rust.call_args_list, archives, strict=True):
                files = profiles[archive.runner_profile]["files"]
                self.assertEqual(call.args[1], {name: raw for name, raw in files.items() if name != member})
                self.assertEqual(dict(archive.files), files)
                with self.assertRaises(TypeError):
                    archive.files[member] = b"replacement"
            rust.reset_mock()
            files = profiles["linux"]["files"]
            raw = files.pop(member)
            with self.assertRaises(ValueError):
                join.collect_collapse_document_archives(*args, **expected)
            rust.assert_not_called()
            files[member] = raw
            files["evidence/unexpected.json"] = b"{}"
            with self.assertRaises(ValueError):
                join.collect_collapse_document_archives(*args, **expected)
            rust.assert_not_called()
            del files["evidence/unexpected.json"]
            profiles["linux"]["archive_format"] = join.host_effect_github.LEGACY_FORMAT
            with self.assertRaisesRegex(ValueError, "selected diagnostic format"):
                join.collect_collapse_document_archives(*args, **expected)
            rust.assert_not_called()
            profiles["linux"]["archive_format"] = join.host_effect_github.DOCUMENT_FORMAT
            files[member] = b"{}"
            with self.assertRaises(ValueError):
                join.collect_collapse_document_archives(*args, **expected)
