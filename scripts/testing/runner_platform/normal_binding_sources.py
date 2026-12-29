"""実行時に照合する観測元と、その検証処理を担う補助モジュール。"""

from .common import InventoryError, digest
from .sources import checked


SDK = "scripts/testing/git_object_sdk/"
ALIAS_JOIN = SDK + "test_msrv_git_alias_join.py"
ALIAS_PROOF = SDK + "test_git_alias_proof.py"
FRAME = SDK + "test_frame_builder.py"
TRACKED_LINKS = SDK + "test_tracked_links.py"
HISTORY_SUPPORT = (
    "prefixedsupport/controller_archive.py",
    "prefixedsupport/controller_images.py",
    "prefixedsupport/normal_entry_fixtures.py",
    "prefixedsupport/resolver_sources.py",
    "prefixedsupport/reviewed_sources.py",
)
JOIN_SUPPORT = (
    "alias_edge_contract.py",
    "alias_edge_fixture.py",
    "alias_join_contract.py",
    "alias_join_fixture.py",
    "prefixedsupport/alias_fixture.py",
    "prefixedsupport/alias_history.py",
) + HISTORY_SUPPORT
PROOF_SUPPORT = (
    "prefixedsupport/alias_authority.py",
    "prefixedsupport/alias_fixture.py",
    "prefixedsupport/alias_history.py",
    "prefixedsupport/alias_mutation.py",
    "prefixedsupport/alias_paths.py",
    "prefixedsupport/alias_schema.py",
    "prefixedsupport/alias_tree.py",
    "prefixedsupport/fixture_source_repairs.py",
    "prefixedsupport/fixture_partitions.py",
    "prefixedsupport/retained_controls.py",
    "prefixedsupport/relevant_git_history.py",
    "prefixedsupport/builder_sources.py",
    "prefixedsupport/msrv_fixtures.py",
) + HISTORY_SUPPORT
FRAME_SUPPORT = (
    "prefixedsupport/builder_cases_virtual.py",
    "prefixedsupport/builder_cases_review.py",
    "prefixedsupport/builder_cases_parent.py",
    "prefixedsupport/frame_builder_fixtures.py",
    "prefixedsupport/builder_sources.py",
    "prefixedsupport/resolver_normal_fixtures.py",
) + HISTORY_SUPPORT
LINK_SUPPORT = (
    "prefixedsupport/relevant_git_scope_fixtures.py",
    "prefixedsupport/relevant_git_repository.py",
    "prefixedsupport/relevant_git_history.py",
    "prefixedsupport/tracked_link_repository.py",
    "prefixedsupport/tracked_link_observations.py",
    "prefixedsupport/tracked_link_parents.py",
    "prefixedsupport/tracked_link_targets.py",
)
SUPPORT = {
    ALIAS_JOIN: JOIN_SUPPORT,
    ALIAS_PROOF: PROOF_SUPPORT,
    FRAME: FRAME_SUPPORT,
    TRACKED_LINKS: LINK_SUPPORT,
}


def verify_sources(root, source, binding):
    relative = source.split("::", 1)[0]
    path = checked(root, root / relative)
    if digest(path.read_bytes()) != binding["source_sha256"]:
        raise InventoryError("normal reviewed source differs: " + source)
    required = SUPPORT.get(relative, ())
    evidence = binding.get("support_sha256", {})
    if type(evidence) is not dict or set(evidence) != set(required):
        raise InventoryError("normal reviewed support domain differs: " + source)
    for name in required:
        dependency = checked(root, path.parent / name)
        if digest(dependency.read_bytes()) != evidence[name]:
            raise InventoryError("normal reviewed support differs: " + name)
