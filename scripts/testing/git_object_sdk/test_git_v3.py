"""Real local Git config isolation and pure complete-domain negative regressions."""

import json
from pathlib import Path
import tempfile
import unittest

from . import msrv_files as F
from .prefixedsupport.normal_entry_fixtures import module_fixture
from .prefixedsupport import git_v3_config as setup
from .prefixedsupport import git_v3_isolation as isolation
from .prefixedsupport import git_v3_receipts as receipts
from .prefixedsupport import git_v3_views as views
from .prefixedsupport import git_v3_domain as domain


def setUpModule():
    global RUN
    RUN = module_fixture(__file__).run


class GitV3(unittest.TestCase):
    def setUp(self):
        self.path = Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=RUN / "scratch"))

    def fixture(self, subpackage=False):
        from .test_git_v2 import GitV2
        fixture = GitV2()
        fixture.path = self.path
        fixture.fixture(subpackage=subpackage)
        self.f = fixture
        return fixture

    def verify(self):
        return self.f.verify_complete()

    def rewrite(self, path, transform):
        value = F.load(path)
        transform(value)
        path.write_text(json.dumps(value))

    def command(self):
        return self.f.frame / "git-object-proof/commands/1/command.json"

    def receipt(self):
        return self.f.frame / "git-collector-receipt.json"

    def reseal(self):
        value = F.load(self.receipt())
        inventory = F.inventory(F.tree_files(self.f.frame / "git-object-proof"))
        F.merge(inventory, F.inventory([self.f.frame / "git-source-proof.json",
                                        self.f.frame / "git-source-admin.json"]))
        value["artifact_sha256"] = inventory
        value["artifact_seal"] = F.canonical(inventory)
        self.receipt().write_text(json.dumps(value))

    protected_config = setup.protected_config
    no_leak = setup.no_leak

    def test_bad_numeric_localconfig_not_read_success(self):
        isolation.bad_numeric_localconfig_not_read_success(self)

    def test_bad_numeric_include_not_read_success(self):
        isolation.bad_numeric_include_not_read_success(self)

    def test_bad_numeric_localconfig_missing_object_raw_failure_no_leak(self):
        isolation.bad_numeric_localconfig_missing_object_raw_failure_no_leak(self)

    def test_bad_numeric_include_missing_object_raw_failure_no_leak(self):
        isolation.bad_numeric_include_missing_object_raw_failure_no_leak(self)

    def test_pure_no_spawn_write_and_same_complete_domain(self):
        isolation.pure_no_spawn_write_and_same_complete_domain(self)

    def test_complete_domain_root_and_subpackage_marker(self):
        isolation.complete_domain_root_and_subpackage_marker(self)

    def test_receipt_missing_rejected(self):
        receipts.receipt_missing_rejected(self)

    def test_receipt_unknown_field_rejected(self):
        receipts.receipt_unknown_field_rejected(self)

    def test_receipt_duplicate_key_rejected(self):
        receipts.receipt_duplicate_key_rejected(self)

    def test_receipt_forged_status_rejected(self):
        receipts.receipt_forged_status_rejected(self)

    def test_receipt_forged_success_cannot_authenticate_source(self):
        receipts.receipt_forged_success_cannot_authenticate_source(self)

    def test_receipt_bool_counts_rejected(self):
        receipts.receipt_bool_counts_rejected(self)

    def test_receipt_artifact_seal_rejected(self):
        receipts.receipt_artifact_seal_rejected(self)

    def test_receipt_artifact_subset_rehashed_rejected(self):
        receipts.receipt_artifact_subset_rehashed_rejected(self)

    def test_receipt_self_cycle_rejected(self):
        receipts.receipt_self_cycle_rejected(self)

    def test_command_missing_rejected(self):
        receipts.command_missing_rejected(self)

    def test_command_unknown_field_resealed_rejected(self):
        receipts.command_unknown_field_resealed_rejected(self)

    def test_command_false_success_resealed_rejected(self):
        receipts.command_false_success_resealed_rejected(self)

    def test_command_bool_success_resealed_rejected(self):
        receipts.command_bool_success_resealed_rejected(self)

    def test_command_other_frame_descriptor_resealed_rejected(self):
        receipts.command_other_frame_descriptor_resealed_rejected(self)

    def test_raw_stdout_modified_even_rehashed_rejected(self):
        views.raw_stdout_modified_even_rehashed_rejected(self)

    def test_raw_stderr_modified_rejected(self):
        views.raw_stderr_modified_rejected(self)

    def test_raw_stderr_missing_rejected(self):
        views.raw_stderr_missing_rejected(self)

    def test_added_artifact_even_resealed_rejected(self):
        views.added_artifact_even_resealed_rejected(self)

    def test_added_empty_directory_rejected(self):
        views.added_empty_directory_rejected(self)

    def test_view_config_changed_even_rehashed_rejected(self):
        views.view_config_changed_even_rehashed_rejected(self)

    def test_view_head_changed_rejected(self):
        views.view_head_changed_rejected(self)

    def test_view_extra_file_resealed_rejected(self):
        views.view_extra_file_resealed_rejected(self)

    def test_view_symlink_rejected(self):
        views.view_symlink_rejected(self)

    def test_command_original_gitdir_not_admitted_resealed(self):
        views.command_original_gitdir_not_admitted_resealed(self)

    def test_command_object_store_binding_resealed_rejected(self):
        views.command_object_store_binding_resealed_rejected(self)

    def test_command_deadline_mismatch_resealed_rejected(self):
        views.command_deadline_mismatch_resealed_rejected(self)

    def test_admin_missing_rejected(self):
        domain.admin_missing_rejected(self)

    def test_object_extra_file_resealed_rejected(self):
        domain.object_extra_file_resealed_rejected(self)

    def test_promisor_store_pending_without_git(self):
        domain.promisor_store_pending_without_git(self)

    def test_binary_identity_tamper_rejected(self):
        domain.binary_identity_tamper_rejected(self)

    def test_unreachable_canonical_object_resealed_rejected(self):
        domain.unreachable_canonical_object_resealed_rejected(self)

    def test_empty_git_domain_is_pure_and_complete(self):
        domain.empty_git_domain_is_pure_and_complete(self)

    def test_empty_git_domain_unknown_proof_schema_rejected(self):
        domain.empty_git_domain_unknown_proof_schema_rejected(self)

    def test_multiple_package_view_domain_survives_json_sorting(self):
        domain.multiple_package_view_domain_survives_json_sorting(self)

    def test_view_missing_file_rejected(self):
        domain.view_missing_file_rejected(self)

    def test_command_extra_directory_resealed_rejected(self):
        domain.command_extra_directory_resealed_rejected(self)
