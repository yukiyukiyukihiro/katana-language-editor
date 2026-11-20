"""Closed documentation contract for the one sealed Windows NTFS source."""

SEALED_NTFS_SOURCE = (
    "scripts/testing/test_kle_host_workflow_fs.py::WorkspaceFilesystemTests."
    "test_windows_junction_ancestor_is_rejected_without_writes"
)


def sealed_ntfs_policy_errors(source, entry):
    from runner_platform.windows_ntfs_unit import ASSIGNMENT, SOURCE_ID

    canonical = dict(classification="P", required_os=["windows"], positive_os=["windows"],
                     negative_os=[], subtest_obligations=[])
    if (source != SEALED_NTFS_SOURCE or SOURCE_ID != SEALED_NTFS_SOURCE
            or ASSIGNMENT != canonical or entry != canonical):
        return [f"sealed NTFS documentation assignment differs: {source}"]
    return []
