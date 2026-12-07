"""Focused archive shape and fixed Rust command tests for host_effect_join."""

import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import host_effect_join as join
import host_effect_collapse_document as collapse_document
import kle_host_workflow_producer as producer

RUN_ID, ATTEMPT, SHA = 42, 1, "a" * 40
SOURCE_ARGS = ("--input", "input.json", "--source-closure", "closure.json",
               "--branches", "branches.json", "--mapping", "mapping.json")
JUMP_FINGERPRINT = "sha256:" + "a" * 64
COLLAPSE_FINGERPRINT = "sha256:" + "b" * 64
EXPECTED = {
    "expected_leaf_id": "source-candidate:" + JUMP_FINGERPRINT,
    "expected_source_candidate_fingerprint": JUMP_FINGERPRINT,
}
UNGROUP_FORMAT = join.host_effect_github.UNGROUP_FORMAT
TRANSFER_FORMAT = join.host_effect_github.TRANSFER_FORMAT
POSITION_FORMAT = join.host_effect_github.POSITION_FORMAT


class HostEffectJoinTests(unittest.TestCase):
    def test_position_shape_is_transfer_base_without_cross_group_diagnostic(self):
        files = _position_archive()
        join.validate_archive_shape(files, archive_format=POSITION_FORMAT)
        for label, wrong_format in (("legacy", join.host_effect_github.LEGACY_FORMAT),
                                    ("ungroup", UNGROUP_FORMAT), ("transfer", TRANSFER_FORMAT),
                                    ("unknown", "unknown")):
            with self.subTest(label=label), self.assertRaises(ValueError):
                join.validate_archive_shape(files, archive_format=wrong_format)
        for label, name in (("cross-group-diagnostic", join.TRANSFER_DIAGNOSTIC_MEMBER),
                            ("transfer-stage", "evidence/transfer-applied.png"),
                            ("ungroup-stage", "evidence/ungroup-applied.png")):
            with self.subTest(label=label), self.assertRaises(ValueError):
                join.validate_archive_shape({**files, name: b"{}"}, archive_format=POSITION_FORMAT)
        index = json.loads(files[join.INDEX_PATH])
        for label, change in (("transfer-schema", {"schema": join.TRANSFER_SCHEMA}),
                              ("native-origin", {"input_origin": "native"}),
                              ("boolean-dimension", {"dimensions": [True, 1]})):
            with self.subTest(label=label), self.assertRaisesRegex(ValueError, "position reorder"):
                join.validate_archive_shape({**files, join.INDEX_PATH: _json_bytes({**index, **change})},
                                            archive_format=POSITION_FORMAT)

    def test_position_join_uses_rust_gate_and_rejects_same_position_formats(self):
        profiles = _position_profiles()
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join, "_run_diagnostic") as rust):
            archives = join.collect_diagnostic_archives(
                RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, archive_format=POSITION_FORMAT, **EXPECTED)
        self.assertEqual(len(archives), 3)
        self.assertEqual(rust.call_count, 3)
        for call in rust.call_args_list:
            self.assertNotIn(join.TRANSFER_DIAGNOSTIC_MEMBER, call.args[1])
            self.assertIn("evidence/functional-source-binding.json", call.args[1])
        for label, profile, old_format in (
                ("linux-legacy", "linux", join.host_effect_github.LEGACY_FORMAT),
                ("linux-ungroup", "linux", UNGROUP_FORMAT),
                ("linux-transfer", "linux", TRANSFER_FORMAT),
                ("macos-legacy", "macos", join.host_effect_github.LEGACY_FORMAT),
                ("macos-ungroup", "macos", UNGROUP_FORMAT),
                ("macos-transfer", "macos", TRANSFER_FORMAT),
                ("windows-legacy", "windows", join.host_effect_github.LEGACY_FORMAT),
                ("windows-ungroup", "windows", UNGROUP_FORMAT),
                ("windows-transfer", "windows", TRANSFER_FORMAT)):
            profiles[profile]["archive_format"] = old_format
            with self.subTest(label=label):
                with patch.object(join.host_effect_github, "verify_all", return_value=profiles), \
                        patch.object(join, "_run_diagnostic") as cargo, \
                        self.assertRaisesRegex(ValueError, "selected diagnostic format"):
                    join.collect_diagnostic_archives(
                        RUN_ID, ATTEMPT, SHA, SOURCE_ARGS,
                        archive_format=POSITION_FORMAT, **EXPECTED)
                cargo.assert_not_called()
            profiles[profile]["archive_format"] = POSITION_FORMAT

    def test_transfer_shape_requires_exact_fixture_layout_and_snapshot_diagnostic(self):
        files = _transfer_archive()
        join.validate_archive_shape(files, archive_format=TRANSFER_FORMAT)
        for wrong_format in (join.host_effect_github.LEGACY_FORMAT, UNGROUP_FORMAT, "unknown"):
            with self.subTest(archive_format=wrong_format), self.assertRaises(ValueError):
                join.validate_archive_shape(files, archive_format=wrong_format)
        for name in (join.TRANSFER_DIAGNOSTIC_MEMBER, "evidence/transfer-settled.png"):
            missing = {key: value for key, value in files.items() if key != name}
            with self.subTest(missing=name), self.assertRaises(ValueError):
                join.validate_archive_shape(missing, archive_format=TRANSFER_FORMAT)
        diagnostic = json.loads(files[join.TRANSFER_DIAGNOSTIC_MEMBER])
        diagnostic["groups_after"] = []
        with self.assertRaisesRegex(ValueError, "diagnostic schema"):
            join.validate_archive_shape({**files, join.TRANSFER_DIAGNOSTIC_MEMBER: _json_bytes(diagnostic)},
                                        archive_format=TRANSFER_FORMAT)

    def test_transfer_join_uses_rust_gate_and_keeps_diagnostic_only_groups_non_authoritative(self):
        profiles = _transfer_profiles()
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join, "_run_diagnostic") as rust):
            archives = join.collect_diagnostic_archives(
                RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, archive_format=TRANSFER_FORMAT, **EXPECTED)
        self.assertEqual(len(archives), 3)
        self.assertEqual(rust.call_count, 3)
        for call in rust.call_args_list:
            self.assertIn(join.TRANSFER_DIAGNOSTIC_MEMBER, call.args[1])

    def test_ungroup_shape_requires_explicit_selection_and_exact_member_set(self):
        files = _ungroup_archive()
        join.validate_archive_shape(files, archive_format=UNGROUP_FORMAT)
        for wrong_format in (join.host_effect_github.LEGACY_FORMAT,
                             join.host_effect_github.DOCUMENT_FORMAT, "unknown"):
            with self.subTest(archive_format=wrong_format), self.assertRaises(ValueError):
                join.validate_archive_shape(files, archive_format=wrong_format)
        for other in (_jump_archive(), _collapse_archive()):
            with self.assertRaisesRegex(ValueError, "tab ungroup stage index"):
                join.validate_archive_shape(other, archive_format=UNGROUP_FORMAT)
        for name in files:
            missing = {key: value for key, value in files.items() if key != name}
            with self.subTest(missing=name), self.assertRaises(ValueError):
                join.validate_archive_shape(missing, archive_format=UNGROUP_FORMAT)
        for name in (join.COLLAPSE_DOCUMENT_MEMBER, "evidence/workspace-effect.json",
                     "evidence/transfer-settled.png", "evidence/native-input.json"):
            with self.subTest(extra=name), self.assertRaises(ValueError):
                join.validate_archive_shape({**files, name: b"{}"}, archive_format=UNGROUP_FORMAT)

    def test_ungroup_index_rejects_other_schemas_native_claims_and_invalid_dimensions(self):
        files = _ungroup_archive()
        index = json.loads(files[join.INDEX_PATH])
        invalid = [
            {**index, **change} for change in (
                {"schema": "kle.functional-tab-reorder-index.v1"},
                {"schema": "kle.functional-tab-ungroup-index.v2"},
                {"input_origin": "native"},
                {"input_origin": "native_raw_input"},
                {"native_input": True},
                {"input_stage": "drag-input"},
                {"dimensions": [True, 1]},
                {"dimensions": [1, 0]},
                {"dimensions": [-1, 1]},
                {"dimensions": [1, 2**32]},
                {"dimensions": [1.0, 1]},
                {"dimensions": [1]},
                {"dimensions": [1, 1, 1]},
            )
        ]
        invalid.extend({k: v for k, v in index.items() if k != name} for name in index)
        duplicate = files[join.INDEX_PATH].replace(b"{", b'{"input_origin":"native",', 1)
        for raw in [*map(_json_bytes, invalid), duplicate]:
            with self.subTest(index=raw), self.assertRaisesRegex(ValueError, "stage (index|dimensions)"):
                join.validate_archive_shape({**files, join.INDEX_PATH: raw}, archive_format=UNGROUP_FORMAT)

    def test_ungroup_join_checks_all_authenticated_formats_before_rust(self):
        for profile in join.PROFILES:
            for other in (join.host_effect_github.LEGACY_FORMAT, join.host_effect_github.DOCUMENT_FORMAT):
                profiles = _ungroup_profiles()
                profiles[profile]["archive_format"] = other
                with self.subTest(profile=profile, other=other):
                    self._reject_before_cargo(profiles, "selected diagnostic format", archive_format=UNGROUP_FORMAT)
        self._reject_before_cargo(_profiles(), "selected diagnostic format", archive_format=UNGROUP_FORMAT)
        self._reject_before_cargo(_ungroup_profiles(), "selected diagnostic format")
        profiles = _ungroup_profiles()
        index = json.loads(profiles["linux"]["files"][join.INDEX_PATH])
        profiles["linux"]["files"][join.INDEX_PATH] = _json_bytes({**index, "input_origin": "native"})
        self._reject_before_cargo(profiles, "tab ungroup stage index", archive_format=UNGROUP_FORMAT)

    def test_ungroup_join_keeps_the_fixed_rust_gate_and_original_bytes(self):
        profiles = _ungroup_profiles()
        args = RUN_ID, ATTEMPT, SHA, SOURCE_ARGS
        options = dict(EXPECTED, archive_format=UNGROUP_FORMAT)

        def check_rust(command, *, cwd, check):
            profile = next(key for key, runner in join.PROFILES.items() if runner == command[-1])
            files = profiles[profile]["files"]
            self.assertEqual(command[:8], ["cargo", "run", "--locked", "-p", "katana-parity-check",
                                           "--", "source-closure", "validate-host-effect-binding"])
            self.assertEqual(command[8:16], list(SOURCE_ARGS))
            self.assertEqual(cwd, join.ROOT)
            self.assertTrue(check)
            root = Path(command[command.index("--artifact-dir") + 1]).parent
            self.assertEqual(Path(command[command.index("--plan") + 1]), root / "host-effect-plan.json")
            self.assertEqual(Path(command[command.index("--record") + 1]), root / "host-effect.json")
            self.assertEqual({path.relative_to(root).as_posix(): path.read_bytes()
                              for path in root.rglob("*") if path.is_file()}, files)

        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join.subprocess, "run", side_effect=check_rust) as cargo):
            archives = join.collect_diagnostic_archives(*args, **options)
            self.assertEqual(tuple(archive.runner_profile for archive in archives), tuple(join.PROFILES))
            self.assertEqual([call.args[0][-1] for call in cargo.call_args_list], list(join.PROFILES.values()))
            self.assertEqual(join.verify_all(*args, **options), join.diagnostic_summary(archives))
            cargo.side_effect = [None, None, subprocess.CalledProcessError(1, "cargo")]
            with self.assertRaises(subprocess.CalledProcessError):
                join.verify_all(*args, **options)

    def test_HEJ_001_accepts_exact_collapse_archive_and_rejects_unknown_member(self):
        files = _collapse_archive()
        join.validate_archive_shape(files)
        files["evidence/extra.json"] = b"{}"
        with self.assertRaises(ValueError):
            join.validate_archive_shape(files)
        self._check_collapse_document_supplement()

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

    def test_HEJ_002_builds_fixed_locked_rust_command(self):
        command = join._command("42", "macos-latest", [
            "--input", "input.json", "--source-closure", "closure.json",
            "--branches", "branches.json", "--mapping", "mapping.json",
        ])
        self.assertEqual(command[:6], ["cargo", "run", "--locked", "-p", "katana-parity-check", "--"])
        self.assertIn("validate-host-effect-binding", command)

    def test_HEJ_003_rejects_malformed_source_args(self):
        with self.assertRaises(ValueError):
            join._command("42", "macos-latest", ["--input", "x"])

    def test_HEJ_004_accepts_exact_markdown_jump_archive(self):
        join.validate_archive_shape(_jump_archive())

    def test_HEJ_005_rejects_missing_or_extra_markdown_jump_members(self):
        for name in _jump_archive():
            files = _jump_archive()
            del files[name]
            with self.assertRaises(ValueError, msg=name):
                join.validate_archive_shape(files)
        for name in ("evidence/workspace-before.json", "evidence/workspace-effect.json",
                     "evidence/result-applied.png", "evidence/preview-only/result-input.png",
                     "evidence/../result-input.png", "evidence/Result-input.png"):
            files = {**_jump_archive(), name: b"extra"}
            with self.assertRaises(ValueError, msg=name):
                join.validate_archive_shape(files)

    def test_HEJ_006_rejects_invalid_markdown_jump_index(self):
        path = "evidence/functional-stage-index.json"
        files = _jump_archive()
        index = json.loads(files[path])
        for change in ({"input_origin": "native"}, {"input_stage": "result-input"},
                       {"input_dimensions": [True, 1]}, {"input_dimensions": [1, 0]},
                       {"settled_dimensions": [1, 2**32]}, {"settled_dimensions": [1.0, 1]},
                       {"settled_dimensions": [1]}, {"settled_dimensions": None},
                       {"schema": "kle.functional-workspace-markdown-jump-index.v2"},
                       {"schema": "kle.functional-deferred-tab-index.v5"}):
            files[path] = json.dumps({**index, **change}).encode()
            with self.assertRaises(ValueError, msg=str(change)):
                join.validate_archive_shape(files)
        del index["settled_dimensions"]
        files[path] = json.dumps(index).encode()
        with self.assertRaises(ValueError):
            join.validate_archive_shape(files)
        files[path] = _jump_archive()[path].replace(b"{", b'{"input_dimensions":[1,1],', 1)
        with self.assertRaises(ValueError):
            join.validate_archive_shape(files)


    def test_HEJ_007_rejects_duplicate_schema_in_both_orders(self):
        for case, files, earlier_schema in (
                ("jump-before-collapse", _collapse_archive(), join.JUMP_SCHEMA),
                ("collapse-before-jump", _jump_archive(), "kle.functional-deferred-tab-index.v1")):
            files[join.INDEX_PATH] = (b'{"schema":' + json.dumps(earlier_schema).encode() +
                                      b"," + files[join.INDEX_PATH][1:])
            with self.subTest(case=case), self.assertRaisesRegex(
                    ValueError, "duplicate functional stage index field"):
                join.validate_archive_shape(files)

    def test_HEJ_008_rejects_nested_duplicates_and_non_utf8(self):
        files = _collapse_archive()
        index = files[join.INDEX_PATH]
        for case, invalid in (
                ("nested-duplicate", index[:-1] + b',"extras":[{"key":1,"key":2}]}'),
                ("utf16", index.decode().encode("utf-16")),
                ("invalid-utf8", index[:-1] + b',"extras":"\xff"}')):
            files[join.INDEX_PATH] = invalid
            with self.subTest(case=case), self.assertRaisesRegex(
                    ValueError, "functional stage index"):
                join.validate_archive_shape(files)

    def test_HEJ_009_rejects_mixed_and_unanimous_wrong_leaves_before_cargo(self):
        for case, jumps in (("mixed-leaves", ("linux",)), ("all-wrong-leaf", ())):
            with self.subTest(case=case):
                self._reject_before_cargo(_profiles(jumps), "leaf or candidate fingerprint mismatch")

    def test_HEJ_010_rejects_candidate_and_input_digest_mismatches_before_cargo(self):
        for field, value, message in (
                ("source_candidate_fingerprint", COLLAPSE_FINGERPRINT, "candidate fingerprint"),
                ("source_closure_sha256", "sha256:" + "e" * 64, "source closure or mapping digest mismatch"),
                ("mapping_sha256", "sha256:" + "e" * 64, "source closure or mapping digest mismatch")):
            profiles = _profiles()
            files = profiles["linux"]["files"]
            binding = json.loads(files["host-effect.json"])
            files["host-effect.json"] = json.dumps({**binding, field: value}).encode()
            with self.subTest(field=field):
                self._reject_before_cargo(profiles, message)

    def test_HEJ_011_rejects_duplicate_binding_identity_before_cargo(self):
        profiles = _profiles()
        files = profiles["linux"]["files"]
        files["host-effect.json"] = b'{"leaf_id":"wrong",' + files["host-effect.json"][1:]
        self._reject_before_cargo(profiles, "duplicate host-effect binding record field")

    def test_HEJ_012_requires_exact_keyword_only_expected_identity(self):
        args = (RUN_ID, ATTEMPT, SHA, SOURCE_ARGS)
        with patch.object(join.host_effect_github, "verify_all") as authenticate:
            with self.assertRaises(TypeError):
                join.verify_all(*args)
            with self.assertRaises(TypeError):
                join.verify_all(*args, *EXPECTED.values())
            for case, key, invalid in (
                    ("empty-leaf", "expected_leaf_id", ""),
                    ("padded-leaf", "expected_leaf_id", EXPECTED["expected_leaf_id"] + " "),
                    ("short-fingerprint", "expected_source_candidate_fingerprint", JUMP_FINGERPRINT[:-1]),
                    ("nonhex-fingerprint", "expected_source_candidate_fingerprint", "sha256:" + "g" * 64)):
                with self.subTest(case=case), self.assertRaisesRegex(ValueError, key):
                    join.verify_all(*args, **{**EXPECTED, key: invalid})
            authenticate.assert_not_called()

    def test_HEJ_013_returns_all_exact_matches_and_propagates_cargo_failure(self):
        profiles = _profiles()
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles) as auth,
              patch.object(join.subprocess, "run") as cargo):
            result = join.verify_all(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED)
            auth.assert_called_once_with(RUN_ID, ATTEMPT, SHA)
            self.assertEqual(result, {
                key: {"profile_id": profile_id, "diagnostic": "passed",
                      "provenance": "authenticated-github-archive"}
                for key, profile_id in join.PROFILES.items()
            })
            self.assertEqual([call.args[0][-1] for call in cargo.call_args_list],
                             list(join.PROFILES.values()))
            cargo.side_effect = [None, None, subprocess.CalledProcessError(1, "cargo")]
            with self.assertRaises(subprocess.CalledProcessError):
                join.verify_all(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED)
            cargo.side_effect = None
            archives = join.collect_diagnostic_archives(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED)
        self.assertEqual(join.diagnostic_summary(archives), result)
        self.assertEqual(tuple(item.runner_profile for item in archives), tuple(join.PROFILES))
        for item in archives:
            authenticated = profiles[item.runner_profile]
            self.assertEqual((item.run_id, item.run_attempt, item.candidate_sha), (RUN_ID, ATTEMPT, SHA))
            self.assertEqual((item.job_id, item.artifact_id, item.artifact_digest),
                             (authenticated["job_id"], authenticated["artifact_id"], authenticated["artifact_digest"]))
            self.assertEqual(item.leaf_id, EXPECTED["expected_leaf_id"])
            self.assertEqual(item.source_candidate_fingerprint, JUMP_FINGERPRINT)
            self.assertEqual(dict(item.files), authenticated["files"])
            authenticated["files"].clear()
            self.assertIn("host-effect.json", item.files)
            with self.assertRaises(TypeError):
                item.files["host-effect.json"] = b"different"

        profiles = _profiles()
        profiles["linux"]["artifact_digest"] = "unbound ZIP digest"
        self._reject_before_cargo(profiles, "invalid authenticated host-effect archive metadata")
        self._check_authenticated_collapse_document_archives()
        self._check_capture_and_upload_namespaces()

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

    def test_HEJ_014_rejects_unanimous_malformed_input_digests_before_cargo(self):
        for field in ("source_closure_sha256", "mapping_sha256"):
            for invalid in (None, 64, "", "c" * 64, "sha256:" + "c" * 63,
                            "sha256:" + "g" * 64, "sha256:" + "C" * 64,
                            "sha256:" + "c" * 64 + "\n"):
                profiles = _profiles()
                for record in profiles.values():
                    files = record["files"]
                    binding = json.loads(files["host-effect.json"])
                    files["host-effect.json"] = json.dumps({**binding, field: invalid}).encode()
                with self.subTest(field=field, invalid=invalid):
                    self._reject_before_cargo(profiles, "input digests must be sha256:")

    def _reject_before_cargo(self, profiles, message, **options):
        with (patch.object(join.host_effect_github, "verify_all", return_value=profiles),
              patch.object(join.subprocess, "run") as cargo):
            with self.assertRaisesRegex(ValueError, message):
                join.verify_all(RUN_ID, ATTEMPT, SHA, SOURCE_ARGS, **EXPECTED, **options)
            cargo.assert_not_called()


def _collapse_archive():
    files = dict.fromkeys(join.COLLAPSE_FIXED, b"{}")
    files[join.INDEX_PATH] = json.dumps({
        "schema": "kle.functional-deferred-tab-index.v1", "input_origin": "synthetic_raw_input",
        "input_stage": "input", "applied_stage": "applied", "settled_stage": "settled",
    }).encode()
    for stage in ("input", "applied", "settled"):
        files[f"evidence/{stage}.png"] = b"png"
        files[f"evidence/{stage}.forwarding.json"] = b"{}"
        files[f"evidence/{stage}.manifest.json"] = b"{}"
    return files


def _profiles(jumps=("macos", "windows", "linux")):
    profiles = {}
    for key in ("macos", "windows", "linux"):
        files = _jump_archive() if key in jumps else _collapse_archive()
        fingerprint = JUMP_FINGERPRINT if key in jumps else COLLAPSE_FINGERPRINT
        files["host-effect.json"] = json.dumps({
            "leaf_id": "source-candidate:" + fingerprint,
            "source_candidate_fingerprint": fingerprint,
            "source_closure_sha256": "sha256:" + "c" * 64,
            "mapping_sha256": "sha256:" + "d" * 64,
        }).encode()
        number = len(profiles) + 1
        profiles[key] = dict(repository=join.host_effect_github.REPO,
                             workflow=join.host_effect_github.WORKFLOW, workflow_id=10,
                             run_id=RUN_ID, run_attempt=ATTEMPT, candidate_sha=SHA,
                             runner_profile=key, runner=join.host_effect_github.RUNNERS[key],
                             job_id=100 + number, artifact_id=200 + number,
                             artifact_name=join.host_effect_github._artifact_name(RUN_ID, ATTEMPT, key),
                             artifact_digest="sha256:" + str(number) * 64,
                             archive_format=join.host_effect_github.LEGACY_FORMAT, files=files)
    return profiles


def _jump_archive():
    index = {
        "schema": "kle.functional-workspace-markdown-jump-index.v1",
        "input_origin": "synthetic_raw_input",
        "input_dimensions": [1200, 800],
        "settled_dimensions": [1000, 800],
    }
    return {
        "host-effect-plan.json": b"{}", "host-effect.json": b"{}",
        "evidence/functional-stage-index.json": json.dumps(index).encode(),
        "evidence/functional-source-binding.json": b"{}",
        "evidence/workspace-markdown-jump-effect.json": b"{}",
        "evidence/result-input.png": b"png",
        "evidence/result-input.forwarding.json": b"{}",
        "evidence/result-input.manifest.json": b"{}",
        "evidence/result-settled.png": b"png",
        "evidence/result-settled.forwarding.json": b"{}",
        "evidence/result-settled.manifest.json": b"{}",
    }


def _ungroup_archive():
    files = {
        "host-effect-plan.json": b"{}", "host-effect.json": b"{}",
        "evidence/functional-stage-index.json": _json_bytes({
            "schema": "kle.functional-tab-ungroup-index.v1",
            "input_origin": "synthetic_raw_input",
            "dimensions": [1200, 800],
        }),
        "evidence/functional-source-binding.json": b"{}",
        "evidence/workspace-before.json": b"{}",
        "evidence/workspace-after.json": b"{}",
        "evidence/workspace-reorder-effect.json": b"{}",
    }
    for stage in ("drag-input", "ungroup-applied", "ungroup-settled"):
        files.update({f"evidence/{stage}.png": b"png", f"evidence/{stage}.forwarding.json": b"{}",
                      f"evidence/{stage}.manifest.json": b"{}"})
    return files


def _transfer_archive():
    before = {"version": 2, "groups": [{"id": "source", "name": "Drag source",
             "color_hex": "#445566", "collapsed": False, "members": ["second.md"]},
            {"id": "target", "name": "Drop target", "color_hex": "#445566",
             "collapsed": False, "members": ["document.md", "third.md"]}]}
    after = {"version": 2, "groups": [{"id": "target", "name": "Drop target",
            "color_hex": "#445566", "collapsed": False,
            "members": ["document.md", "third.md", "second.md"]}]}
    diagnostic = {"applied_stage": "transfer-applied",
                  "classification": "diagnostic_only_not_intake_validation",
                  "groups_after": after["groups"], "groups_before": before["groups"],
                  "input_stage": "drag-input", "settled_stage": "transfer-settled",
                  "source_group": "source", "target_group": "target"}
    files = {**_ungroup_archive(), "evidence/workspace-before.json": _json_bytes(before),
             "evidence/workspace-after.json": _json_bytes(after),
             "evidence/cross-group-transfer-diagnostic.json": _json_bytes(diagnostic),
             join.INDEX_PATH: _json_bytes({"schema": join.TRANSFER_SCHEMA,
                 "input_origin": "synthetic_raw_input", "dimensions": [1264, 704]})}
    for stage in ("ungroup-applied", "ungroup-settled"):
        for suffix in ("png", "forwarding.json", "manifest.json"):
            files.pop(f"evidence/{stage}.{suffix}")
    for stage in join.TRANSFER_STAGES[1:]:
        files.update({f"evidence/{stage}.{suffix}": b"{}" for suffix in ("png", "forwarding.json", "manifest.json")})
    files.pop("evidence/drag-input.claim", None)
    return files


def _transfer_profiles():
    profiles = _profiles()
    for profile in profiles.values():
        profile["archive_format"] = TRANSFER_FORMAT
        profile["files"] = {**_transfer_archive(), "host-effect.json": profile["files"]["host-effect.json"]}
    return profiles


def _position_archive():
    files = _transfer_archive()
    files.pop(join.TRANSFER_DIAGNOSTIC_MEMBER)
    for stage in join.TRANSFER_STAGES[1:]:
        for suffix in ("png", "forwarding.json", "manifest.json"):
            files.pop(f"evidence/{stage}.{suffix}")
    for stage in join.POSITION_STAGES[1:]:
        files.update({f"evidence/{stage}.{suffix}": b"{}"
                      for suffix in ("png", "forwarding.json", "manifest.json")})
    files[join.INDEX_PATH] = _json_bytes({"schema": join.POSITION_SCHEMA,
                                          "input_origin": "synthetic_raw_input",
                                          "dimensions": [1264, 704]})
    return files


def _position_profiles():
    profiles = _profiles()
    for profile in profiles.values():
        profile["archive_format"] = POSITION_FORMAT
        profiles_files = _position_archive()
        profiles_files["host-effect.json"] = profile["files"]["host-effect.json"]
        profile["files"] = profiles_files
    return profiles


def _ungroup_profiles():
    profiles = _profiles()
    for profile in profiles.values():
        profile["archive_format"] = UNGROUP_FORMAT
        profile["files"] = {**_ungroup_archive(), "host-effect.json": profile["files"]["host-effect.json"]}
    return profiles


def _collapse_document_profiles(member):
    profiles = _profiles(())
    for key, profile in profiles.items():
        profile["archive_format"] = join.host_effect_github.DOCUMENT_FORMAT
        supplement, files = _document_fixture(root=f"/workspace/{key}")
        original = profile["files"]
        profile["files"] = {name: original[name] for name in join.COLLAPSE_FIXED if name != join.INDEX_PATH}
        profile["files"].update(files)
        for sample in supplement["samples"]:
            stage = sample["stage_id"]
            profile["files"][f"evidence/{stage}.png"] = b"png"
            profile["files"][f"evidence/{stage}.manifest.json"] = b"{}"
        profile["files"][member] = _json_bytes(supplement)
    return profiles


def _json_bytes(value):
    return json.dumps(value, ensure_ascii=False).encode("utf-8")


def _document_fixture(root="/workspace", separator="/"):
    stages = ("collapse-input", "collapse-applied", "collapse-settled")
    names = ("second.md", "document.md", "document.md")
    texts = {"document.md": "\u65e5\u672c\u8a9e \u2b50\ufe0f\n", "second.md": "second\n"}
    group = "group_fixture"
    index = {"schema": "kle.functional-deferred-tab-index.v2", "input_origin": "synthetic_raw_input",
             "input_stage": stages[0], "applied_stage": stages[1], "settled_stage": stages[2],
             "workspace_group_key": group, "dimensions": [1, 1]}
    effect = {"schema": "kle.deferred-tab-effect-diagnostic.v2", "workspace_group_key": group,
              "binding_epoch": 2, "successful_session_writes": 1}
    samples = []
    files = {join.INDEX_PATH: _json_bytes(index)}
    previous = None
    for ordinal, (stage, name, key) in enumerate(zip(stages, names, ("queued", "applied", "settled")), 1):
        active = {"path": f"{root}{separator}{name}", "text": texts[name], "revision": 1,
                  "selection_anchor": 0, "selection_focus": 0}
        stamp = {"frame_number": ordinal, "frame_serial": ordinal + 1}
        effect[key] = stamp
        host = {k: v for k, v in active.items() if k != "revision"}
        host.update(kind="text", document_revision=1, binding_epoch=min(ordinal, 2),
                    active_index=int(ordinal == 1))
        receipt = {"root_identity": "e" * 64, "frame_serial": stamp["frame_serial"], "consumed_once": True}
        files[f"evidence/{stage}.forwarding.json"] = _json_bytes({
            "schema": "kle.functional-frame-forwarding.v2", "stage_id": stage,
            "host": {"before": previous or host, "after": host}, "pass_receipts": [receipt],
        })
        previous = host
        document = {"active": active, "document_md_bytes": list(texts["document.md"].encode()),
                    "second_md_bytes": list(texts["second.md"].encode())}
        samples.append({"stage_id": stage, "sampled": "before_pointer_press" if ordinal == 1 else "after_frame",
                        "observation": {"document": document, "stamp": stamp}})
    files["evidence/workspace-effect.json"] = _json_bytes(effect)
    return {"purpose": "local_untrusted_diagnostic_only", "input_origin": "synthetic_raw_input",
            "samples": samples}, files


if __name__ == "__main__":
    unittest.main()
