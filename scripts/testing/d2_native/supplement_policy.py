"""Closed A13 source contract, independent of runtime discovery."""

from .contract import HOST_TARGET, ROOT_TARGET, keys, require

HOST = "workspace_owner::projection::scope::tests::replacement_tests::"
ALWAYS = (
    (HOST_TARGET, HOST + "d2_f3_replacement_rejects_opaque_effect_preserving_nonempty_notices"),
    (HOST_TARGET, HOST + "d2_f3_current_scope_applies_after_stale_rejection_preserving_notices"),
    (ROOT_TARGET, "native_frames::tests::d2_native_frames_serializer_preserves_exact_protocol_types_and_keys"),
    (ROOT_TARGET, "native_frames::tests::d2_native_frames_rejects_partial_wrong_order_and_failed_facts"),
    (ROOT_TARGET, "native_lock::tests::d2_native_lock_pure_validator_requires_exact_fields_and_invocation"),
    (ROOT_TARGET, "native_lock::tests::d2_native_lock_pure_validator_rejects_extra_duplicate_bool_and_float"),
    (ROOT_TARGET, "native_policy::tests::d2_native_policy_accepts_complete_synthetic_qualification_without_io"),
    (ROOT_TARGET, "native_policy::tests::d2_native_policy_rejects_every_missing_qualification_without_env_mutation"),
    (ROOT_TARGET, "native_policy::tests::d2_native_policy_rejects_wrong_markers_platform_and_checkout"),
    (ROOT_TARGET, "native_policy::tests::d2_native_policy_rejects_invalid_run_numbers_and_unbound_paths"),
)
MAC = (
    (ROOT_TARGET, "native_paths::tests::d2_native_paths_rejects_nonprivate_or_nonfresh_directory"),
    (ROOT_TARGET, "native_paths::tests::d2_native_paths_rejects_symlink_lock_and_stale_invocation"),
    (ROOT_TARGET, "native_paths::tests::d2_native_paths_rejects_replaced_directory_identity"),
)
SOURCE_PATHS = (
    "tools/kle-storybook-host/src/projection.rs",
    "tools/kle-storybook-host/src/workspace_owner/projection/scope.rs",
    "tools/kle-storybook-host/src/workspace_owner/projection/scope_tests/replacement_tests.rs",
    "tools/kle-storybook/tests/workspace_projection_candidate/lifecycle.rs",
    *("tools/kle-storybook/tests/workspace_projection_candidate/" + name + "_tests.rs"
      for name in ("native_frames", "native_lock", "native_paths", "native_policy")),
)


def literal_rows():
    packages = {HOST_TARGET: "kle-storybook-host", ROOT_TARGET: "kle-storybook"}
    return [dict(package=packages[target], target=target, id=name, cfg=cfg)
            for cfg, domain in (("always", ALWAYS), ("macos-native-acceptance", MAC))
            for target, name in domain]


def select(value, base, system):
    keys(value, ("schema", "rust_ids", "source_paths"))
    require(value["schema"] == "kle.d2.supplements.v2", "invalid supplemental schema")
    require(type(value["source_paths"]) is list and all(type(path) is str for path in value["source_paths"])
            and sorted(value["source_paths"]) == sorted(SOURCE_PATHS), "supplement source-path drift")
    require(type(value["rust_ids"]) is list and len(value["rust_ids"]) == 13, "fixed A13 required")
    for row in value["rust_ids"]:
        keys(row, ("package", "target", "id", "cfg"))
        require(all(type(item) is str for item in row.values()), "invalid supplemental type")
    rows = sorted(value["rust_ids"], key=lambda row: (row["target"], row["id"]))
    require(rows == sorted(literal_rows(), key=lambda row: (row["target"], row["id"])), "A13/cfg drift")
    require(system in ("Darwin", "Linux", "Windows"), "unknown compile OS")
    all_ids = set(ALWAYS) | set(MAC)
    require(not all_ids & base, "supplement/base collision")
    required = all_ids if system == "Darwin" else set(ALWAYS)
    absent = all_ids - required
    require(not required & absent and required | absent == all_ids, "non-disjoint supplement partition")
    return required, absent


def observed(required, absent, listed, passed):
    require(required <= listed and required <= passed, "required supplemental ID missing")
    require(not absent & (listed | passed), "compile-absent ID observed")
