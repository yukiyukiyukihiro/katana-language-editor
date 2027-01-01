#[cfg(test)]
#[path = "validator_tests.rs"]
mod validator_tests;

#[cfg(test)]
#[path = "validator_test_storybook.rs"]
mod validator_test_storybook;
#[cfg(test)]
#[path = "validator_test_support.rs"]
mod validator_test_support;

#[cfg(test)]
pub(in crate::source_closure) fn profile_partition_fixture(
    root: super::model::ManifestRoot,
) -> (
    super::model::LeafStatusRecord,
    super::model::ActionOriginsArtifact,
) {
    validator_test_support::profile_partition_fixture(root)
}
