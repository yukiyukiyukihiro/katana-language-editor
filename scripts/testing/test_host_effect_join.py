"""Focused archive shape and fixed Rust command tests for host_effect_join."""

import json
import unittest
from unittest.mock import patch
import host_effect_join as join
from host_join_fixture import (
    RUN_ID, ATTEMPT, SHA, SOURCE_ARGS,
    JUMP_FINGERPRINT, COLLAPSE_FINGERPRINT, EXPECTED, UNGROUP_FORMAT,
    TRANSFER_FORMAT, POSITION_FORMAT, _collapse_archive, _profiles,
    _jump_archive, _json_bytes, _corrupt_profiles, _corrupt_profile,
)
from host_join_tabs import (
    _ungroup_archive, _transfer_archive, _position_archive, _position_profiles,
    _ungroup_profiles, _invalid_group_indexes,
)
from host_join_document_checks import DocumentChecks
from host_join_checks import JoinChecks
from host_join_tab_checks import TabChecks


class HostEffectJoinTests(TabChecks, DocumentChecks, JoinChecks, unittest.TestCase):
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
        self.check_position_binding(profiles)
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
                self.reject_position_format(profiles)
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
        self.reject_transfer_diagnostic(files)

    def test_transfer_join_uses_rust_gate_and_keeps_diagnostic_only_groups_non_authoritative(self):
        self.check_transfer_binding()

    def test_ungroup_shape_requires_explicit_selection_and_exact_member_set(self):
        files = _ungroup_archive()
        join.validate_archive_shape(files, archive_format=UNGROUP_FORMAT)
        for wrong_format in (join.host_effect_github.LEGACY_FORMAT,
                             join.host_effect_github.DOCUMENT_FORMAT, "unknown"):
            with self.subTest(archive_format=wrong_format), self.assertRaises(ValueError):
                join.validate_archive_shape(files, archive_format=wrong_format)
        self.reject_unrelated_archives()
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
        for raw in _invalid_group_indexes(files):
            with self.subTest(index=raw), self.assertRaisesRegex(ValueError, "stage (index|dimensions)"):
                join.validate_archive_shape({**files, join.INDEX_PATH: raw}, archive_format=UNGROUP_FORMAT)

    def test_ungroup_join_checks_all_authenticated_formats_before_rust(self):
        for profile in join.PROFILES:
            for other in (join.host_effect_github.LEGACY_FORMAT, join.host_effect_github.DOCUMENT_FORMAT):
                profiles = _ungroup_profiles()
                profiles[profile]["archive_format"] = other
                with self.subTest(profile=profile, other=other):
                    self._reject_before_cargo(profiles, "selected diagnostic format", archive_format=UNGROUP_FORMAT)
        self.reject_ungroup_misbindings()

    def test_ungroup_join_keeps_the_fixed_rust_gate_and_original_bytes(self):
        self.check_ungroup_binding()

    def test_HEJ_001_accepts_exact_collapse_archive_and_rejects_unknown_member(self):
        self.check_collapse_members()
        self._check_collapse_document_supplement()

    def test_HEJ_002_builds_fixed_locked_rust_command(self):
        self.check_locked_command()

    def test_HEJ_003_rejects_malformed_source_args(self):
        self.reject_malformed_command()

    def test_HEJ_004_accepts_exact_markdown_jump_archive(self):
        join.validate_archive_shape(_jump_archive())

    def test_HEJ_005_rejects_missing_or_extra_markdown_jump_members(self):
        self.check_jump_members()

    def test_HEJ_006_rejects_invalid_markdown_jump_index(self):
        self.check_jump_indexes()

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
            profiles = _corrupt_profile(field, value)
            with self.subTest(field=field):
                self._reject_before_cargo(profiles, message)

    def test_HEJ_011_rejects_duplicate_binding_identity_before_cargo(self):
        self.reject_duplicate_identity()

    def test_HEJ_012_requires_exact_keyword_only_expected_identity(self):
        args = (RUN_ID, ATTEMPT, SHA, SOURCE_ARGS)
        with patch.object(join.host_effect_github, "verify_all") as authenticate:
            self.reject_positional_expected(args)
            for case, key, invalid in (
                    ("empty-leaf", "expected_leaf_id", ""),
                    ("padded-leaf", "expected_leaf_id", EXPECTED["expected_leaf_id"] + " "),
                    ("short-fingerprint", "expected_source_candidate_fingerprint", JUMP_FINGERPRINT[:-1]),
                    ("nonhex-fingerprint", "expected_source_candidate_fingerprint", "sha256:" + "g" * 64)):
                with self.subTest(case=case), self.assertRaisesRegex(ValueError, key):
                    join.verify_all(*args, **{**EXPECTED, key: invalid})
            authenticate.assert_not_called()

    def test_HEJ_013_returns_all_exact_matches_and_propagates_cargo_failure(self):
        self.check_authenticated_bindings()
        self._check_authenticated_collapse_document_archives()
        self._check_capture_and_upload_namespaces()

    def test_HEJ_014_rejects_unanimous_malformed_input_digests_before_cargo(self):
        for field in ("source_closure_sha256", "mapping_sha256"):
            for invalid in (None, 64, "", "c" * 64, "sha256:" + "c" * 63,
                            "sha256:" + "g" * 64, "sha256:" + "C" * 64,
                            "sha256:" + "c" * 64 + "\n"):
                profiles = _corrupt_profiles(field, invalid)
                with self.subTest(field=field, invalid=invalid):
                    self._reject_before_cargo(profiles, "input digests must be sha256:")


if __name__ == "__main__":
    unittest.main()
