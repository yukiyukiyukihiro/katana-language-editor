pub(super) const RAW_SHA256: &str =
    "sha256:e407010fb3ec0917631cf1e91342be1ec0c3d3bf3186936cc0c10878e72bc611";

const REQUIREMENT_ENTRY_COUNT: usize = 260;
const SOURCE_FILE_COUNT: usize = 612;
const BRANCH_COUNT: usize = 11027;
const UNBOUND_BRANCH_COUNT: usize = 8337;
const REQUIREMENT_UNRESOLVED_COUNT: usize = 5;
const ACTION_UNRESOLVED_COUNT: usize = 44831;
pub(super) const SEMANTIC_UNCLASSIFIED_COUNT: usize = 23;

pub(super) const RETAINED_ARRAYS: &[(&str, usize)] = &[
    (
        "/requirement_source_inventory/rows",
        super::super::row_selection::REQUIREMENT_COUNT,
    ),
    (
        "/requirement_source_inventory/entries",
        REQUIREMENT_ENTRY_COUNT,
    ),
    ("/source_closure/files", SOURCE_FILE_COUNT),
    ("/branch_catalog/branches", BRANCH_COUNT),
    ("/branch_catalog/unclassified_branch_ids", BRANCH_COUNT),
    (
        "/all_requirement_bindings/unbound_branches",
        UNBOUND_BRANCH_COUNT,
    ),
    (
        "/all_requirement_bindings/unresolved",
        REQUIREMENT_UNRESOLVED_COUNT,
    ),
    (
        "/source_action_bindings/unresolved",
        ACTION_UNRESOLVED_COUNT,
    ),
];
