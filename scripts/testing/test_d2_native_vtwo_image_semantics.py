"""Independent image semantic UNIT negatives; no filesystem/native operations."""

import unittest

from d2_native.app_contract import parse
from d2_native.app_unit_support import SHA, TOKEN, child
from d2_native.source import packed


class ImageSemanticsTests(unittest.TestCase):
    def reject(self, index, path, value):
        record = child()
        target = record["images"]["cases"][index]
        for key in path[:-1]:
            target = target[key]
        target[path[-1]] = value
        with self.assertRaises(ValueError):
            parse(packed(record), SHA, 123, 2, TOKEN)

    def test_ax_focus_selection_operation_chain(self):
        for index in range(3):
            for stage in ("focus_frame", "preparation", "frame"):
                for key, invalid in (("passes", 0), ("passes", 2), ("event_cardinality", 0),
                                     ("root_identity", ""), ("root_identity", "wrong-root"),
                                     ("binding_epoch", 5), ("target_node", 11), ("focused_node", 11),
                                     ("record_hash", ""), ("accessibility_snapshot_hash", "")):
                    with self.subTest(index=index, stage=stage, field=key, value=invalid):
                        self.reject(index, (stage, key), invalid)
            for stage, ticket in (("focus_frame", 2), ("preparation", 1),
                                  ("preparation", 3), ("frame", 2)):
                self.reject(index, (stage, "ticket"), ticket)

    def test_exact_typed_diagnostic_outcome_disposition_delivery(self):
        for index in range(3):
            for key, invalid in (("kind", "arbitrary-error"), ("disposition", "ignored"),
                                 ("frame_ticket", 2), ("delivered_after", 2),
                                 ("delivered_after", 4), ("sink_after", 10), ("sink_after", 9)):
                self.reject(index, ("effect", key), invalid)
            for key, invalid in (("variant", "other-error"), ("path", "../fixed.jpg"),
                                 ("io_kind", "other")):
                self.reject(index, ("effect", "outcome", key), invalid)
            self.reject(index, ("effect", "disposition"), "known-failure" if index == 0 else "observed")
        self.reject(2, ("effect", "outcome", "path"), None)
        self.reject(2, ("effect", "outcome", "io_kind"), None)

    def test_exact_documents_selection_revision_and_history(self):
        for index in range(3):
            for phase in ("before", "after"):
                for key, invalid in (("text", "different"), ("anchor", 1), ("focus", 1),
                                     ("revision", 0), ("undo_len", 2), ("redo_len", 1)):
                    self.reject(index, (phase, key), invalid)
                for text in ("ébc", "\ud800"):
                    record = child()
                    record["images"]["cases"][index][phase]["text"] = text
                    record["images"]["cases"][index][phase]["anchor"] = 1
                    with self.assertRaises(ValueError):
                        parse(packed(record), SHA, 123, 2, TOKEN)
            self.reject(index, ("before", "anchor"), 4)
        record = child()
        record["images"]["cases"][0]["before"]["revision"] = 18446744073709551615
        record["images"]["cases"][0]["after"]["revision"] = 0
        with self.assertRaises(ValueError):
            parse(packed(record), SHA, 123, 2, TOKEN)

    def test_all_paths_bytes_entries_directories_identity_and_temporary(self):
        for index in range(3):
            self.reject(index, ("source_path",), "../input.jpg")
            for key in ("document_path", "asset_path"):
                for invalid in ("/absolute", "../escape", "./a.md", "images//fixed.jpg", "wrong.jpg"):
                    self.reject(index, ("files", key), invalid)
            for key in ("document_before", "document_after"):
                self.reject(index, ("files", key), [97, 98, 100])
            for key in ("entries_before", "entries_after"):
                for invalid in ([], ["a.md"], ["input.jpg", "a.md"], ["a.md", "a.md", "input.jpg"],
                                ["../escape", "a.md", "input.jpg"], ["./a.md", "a.md", "input.jpg"],
                                ["a.md", "input.jpg", "z-temp"]):
                    self.reject(index, ("files", key), invalid)
            self.reject(index, ("files", "temporary_count"), 1)
        self.reject(0, ("files", "asset_after"), [0] * 868)
        self.reject(0, ("files", "asset_before"), [])
        self.reject(1, ("files", "asset_after"), [])
        self.reject(2, ("files", "asset_before"), [110, 108, 100])
        self.reject(2, ("files", "asset_after"), [110, 108, 100])
        for key in ("identity_before", "identity_after"):
            for invalid in ([], [1], [1, 2, 3], [True, 2], [1, 3]):
                self.reject(2, ("files", key), invalid)
        self.reject(0, ("files", "identity_before"), [1, 2])
        self.reject(1, ("files", "identity_after"), [1, 2])

    def test_failure_modes_flags_probes_cleanup_and_nullable_values(self):
        for key, invalids in (("asset_mode", (0o40644, 0o100444, 4294967296)),
                              ("parent_mode", (0o100755, 0o40555, 4294967296))):
            for invalid in invalids:
                self.reject(2, ("failure_condition", key), invalid)
        for invalid in (0, 1, 4, 4294967298):
            self.reject(2, ("cleanup", "immutable_during"), invalid)
        self.reject(2, ("cleanup", "immutable_restored"), 2)
        for index in (0, 1):
            for key in ("immutable_during", "immutable_restored"):
                self.reject(index, ("cleanup", key), 0)
            self.reject(index, ("failure_condition",), {})

    def test_exact_caller_settings_and_opaque_preservation(self):
        for index in range(3):
            for phase in ("ingest_before", "ingest_after"):
                for key, invalid in (("image_save_directory", "other"), ("image_name_format", "other"),
                                     ("opaque", [2]), ("show_confirmation_dialog", {"opaque": False})):
                    self.reject(index, ("settings", phase, key), invalid)
            for phase in ("opaque_before", "opaque_after"):
                self.reject(index, ("settings", phase), [7, "changed"])

    def test_opaque_hashes_independent_revisions_and_case_roots_are_not_overconstrained(self):
        record = child()
        for index, case in enumerate(record["images"]["cases"]):
            for stage in ("focus_frame", "preparation", "frame"):
                case[stage].update(record_hash="opaque", accessibility_snapshot_hash="not-a-hex-digest",
                                   root_identity=f"different-case-root-{index}",
                                   state_revision=18446744073709551615, presentation_revision=0)
        record["images"]["cases"][2]["cleanup"]["immutable_during"] = 6
        self.assertEqual(parse(packed(record), SHA, 123, 2, TOKEN), record)
