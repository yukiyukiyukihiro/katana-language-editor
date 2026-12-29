"""R2 alias vectors. Real loose objects, fixed Git; no old test inheritance."""

from pathlib import Path
import tempfile
import unittest

from . import msrv_files as F, msrv_git_alias as A
from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport.alias_fixture import AliasFixture
from .prefixedsupport.alias_history import reviewed_fixtures
from .prefixedsupport import (alias_tree as tree, alias_mutation as mutation, alias_paths as paths,
                              alias_schema as schema, alias_authority as authority, alias_history as history)


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


def classify(identifier):
    owner = identifier.split("::", 1)[-1].rsplit(".", 1)[0].rsplit(".", 1)[-1]
    return "sdk-git-alias-schema" if owner == "AliasSchemaTests" else "sdk-git-alias-real"


class AliasProofTests(unittest.TestCase):
    def fixture(self, **kwargs):
        return AliasFixture(RUN / "scratch", **kwargs)

    def assert_rejected(self, fixture, pattern):
        with self.assertRaisesRegex((ValueError, KeyError, OSError), pattern):
            fixture.verify()

    def test_file_alias_parent_targets_complete_package(self):
        tree.file_alias(self)

    def test_tree_alias_proves_complete_target_subtree(self):
        for root_package in (False, True):
            with self.subTest(root_package=root_package):
                f = tree.complete_subtree(self, root_package)
                for missing in ("shared/one.rs", "shared/nested/two.rs"):
                    with self.subTest(missing=missing):
                        retired = f.retire(missing)
                        self.assert_rejected(f, "complete tree entries")
                        retired.rename(f.checkout / missing)

    def test_sibling_code_alias_requires_only_target_file_and_ancestors(self):
        tree.sibling_code(self)

    def test_unused_checkout_subtrees_and_blobs_not_required(self):
        tree.unused_subtrees(self)

    def test_required_target_ancestor_tree_missing_rejected(self):
        tree.missing_ancestor(self)

    def test_all_commands_still_commit_or_tree_with_original_caps(self):
        for remove_blobs in (False, True):
            with self.subTest(remove_blobs=remove_blobs):
                tree.command_caps(self, remove_blobs)

    def test_target_tree_reuse_deduplicates_needed_objects(self):
        tree.deduplicated_objects(self)

    def test_authenticated_forward_tree_then_parent_positive(self):
        for prefix in ("src", "missing", "README.md", "build.rs"):
            with self.subTest(prefix=prefix):
                paths.forward_tree(self, prefix)

    def test_alias_hash_type_raw_or_identity_tamper_rejected(self):
        for case in ("raw_bytes", "raw_hex", "raw_sha256", "blob_oid", "regular", "link_identity"):
            with self.subTest(case=case):
                mutation.alias_tamper(self, case)

    def test_target_file_or_tree_tamper_even_resealed_rejected(self):
        for case in ("bytes", "execute", "missing_child", "extra_child", "empty_directory", "target_identity"):
            with self.subTest(case=case):
                mutation.target_tamper(self, case)

    def test_lock_checkout_package_and_other_frame_binding_rejected(self):
        for case in ("metadata_revision", "lock_revision", "package_path", "checkout_root", "other_frame", "resolver_passed"):
            with self.subTest(case=case):
                mutation.lock_tamper(self, case)

    def test_escape_chain_cycle_missing_and_untracked_targets_rejected(self):
        for case, raw in (("absolute", b"/outside"), ("escape_return", b"../../winit/Cargo.toml"),
                          ("target_link", b"README.md"), ("two_link_cycle", b"b"),
                          ("self_tree", b"../winit"), ("ancestor_tree", b".."),
                          ("missing", b"../absent"), ("untracked", b"../untracked"),
                          ("special", b"../README.md")):
            with self.subTest(case=case):
                mutation.invalid_target(self, case, raw)
        f = self.fixture(extra={"unrelated/a": ("alias", b"b"), "unrelated/b": ("alias", b"a")})
        f.collect()
        self.assertNotIn("unrelated/a", f.snapshot()["aliases"])

    def test_complete_package_and_reachable_alias_records_exact(self):
        for case in ("untracked", "missing_file", "missing_alias", "target_alias_record", "extra_alias_record", "partial_target_tree"):
            with self.subTest(case=case):
                mutation.incomplete_records(self, case)

    def test_global_strict_paths_and_registry_symlinks_still_rejected(self):
        f = self.fixture()
        for location in ("source", "checkout", "admin", "store", "artifact", "registry"):
            with self.subTest(location=location):
                paths.strict_path(self, f, location)
        for location in ("checkout", "admin", "store", "artifact"):
            with self.subTest(boundary=location):
                paths.symlink_boundary(self, location)

    def test_pure_revalidation_no_spawn_write_and_two_observations(self):
        paths.pure_revalidation(self)

    def test_original_test_and_fixture_bytes_preserved(self):
        base = history.baseline(self, __file__)
        protected = base.protected
        for relative, expected in protected.items():
            with self.subTest(relative=relative):
                history.check_source(self, base, relative, expected)
        history.reject_changes(self, RUN, base)


class AliasSchemaTests(unittest.TestCase):
    def test_v2_proof_keeps_record_shape_and_commit_tree_objects_only(self):
        with tempfile.TemporaryDirectory() as directory:
            frame = Path(directory)
            area = frame / "git-object-proof"
            area.mkdir()
            for raw, kind in ((b"commit 0\0", "commit"), (b"tree 0\0", "tree")):
                with self.subTest(kind=kind):
                    schema.accepted_object(self, frame, area, raw, kind)
            for raw in (b"blob 0\0", b"tree 1\0", b"tree 00\0", b"tree 0", b"unknown 0\0"):
                with self.subTest(raw=raw.hex()):
                    schema.invalid_object(self, frame, area, raw)
        schema.invalid_rows(self)

    def test_alias_target_exact_types_unknown_duplicate_and_missing_fields(self):
        original = schema.valid_alias()
        for location in ("alias", "identity", "target", "target_identity"):
            for change in ("missing", "extra", "bool"):
                with self.subTest(location=location, change=change):
                    schema.invalid_field(self, original, location, change)
        for raw in (b'{"a":1,"a":2}', b'{"n":NaN}', b'{"n":Infinity}'):
            with self.subTest(raw=raw.decode()):
                with self.assertRaises(ValueError):
                    F.decode(raw)
        for role in ("complete", "ancestor", "unknown", True):
            with self.subTest(role=role):
                schema.tree_role(self, role)
        for value in ({".": {"oid": "a" * 40}}, {".": {"oid": "a" * 40, "role": "ancestor", "extra": 1}}):
            with self.subTest(tree=value):
                with self.assertRaises(ValueError):
                    A.trees_schema(value)

    def test_raw_hex_and_blob_hash_are_not_target_content_hash(self):
        schema.blob_hash(self)

    def test_parent_components_are_checked_before_cancellation(self):
        for prefix in ("src", "missing", "alias", "regular"):
            with self.subTest(prefix=prefix):
                schema.parent_check(self, prefix)

    def test_invalid_relative_raw_targets_rejected(self):
        for raw in (b"", b"a\0b", b"/a", b"a//b", b"./a", b"a/./b", b".git/x", b"a/", b"../.git/config", b"\xff"):
            with self.subTest(raw=raw.hex()):
                with self.assertRaises((ValueError, UnicodeError)):
                    A.raw_parts(raw)
        self.assertEqual(A.raw_parts(b"../README.md"), ["..", "README.md"])

    def test_canonical_json_roundtrip_and_version_boundaries(self):
        schema.canonical(self, __file__)
        for proof_schema, admin_schema in (("kle-sdk-git-objects-v1", A.ADMIN), (A.PROOF, "kle-sdk-git-admin-v1")):
            with self.subTest(proof_schema=proof_schema, admin_schema=admin_schema):
                schema.version_rejection(self, proof_schema, admin_schema)


class AliasAuthorityRegressionTests(unittest.TestCase):
    def fixture(self):
        return AliasFixture(RUN / "scratch", extra={
            "winit/shared": ("alias", b"../shared"), "shared/x": ("file", b"x"),
            "shared/nested/y": ("file", b"y")})

    def test_actual_entries_stop_at_first_unknown_package_or_target(self):
        for relative in ("winit", "shared"):
            with self.subTest(relative=relative):
                authority.first_unknown_entry(self, relative)

    def test_schema_valid_alias_authority_resealed_commit_and_live_reject(self):
        for live in (False, True):
            with self.subTest(live=live):
                authority.resealed_commit(self, live)

    def test_schema_valid_tree_role_oid_and_target_subset_resealed_reject(self):
        for case in ("role", "oid", "target_subset"):
            with self.subTest(case=case):
                authority.resealed_tree(self, case)

    def test_schema_valid_required_tree_proof_subset_resealed_reject(self):
        authority.required_tree_subset(self)
