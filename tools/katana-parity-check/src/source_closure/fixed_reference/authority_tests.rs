use super::{MAX_OBJECT_BYTES, PinnedGitSourceAuthority};
const FIXTURE_LIMIT: usize = 256;
const CHECKOUT_LIMIT: usize = 8;
const OVER_LIMIT: usize = 7;
const ZERO_LIMIT: usize = 0;
const FIXTURE_BYTES: &[u8] = b"expected";
const MODE_REGULAR: u32 = 0o100644;
const MODE_EXECUTABLE: u32 = 0o100755;
const MODE_TREE: u32 = 0o040000;
const MODE_SYMLINK: u32 = 0o120000;
const MODE_SUBMODULE: u32 = 0o160000;
const MODE_NONSTANDARD: u32 = 0o100600;

#[test]
fn private_fixture_limit_cannot_exceed_production_limit() {
    let root = std::path::Path::new("unused");
    assert!(super::PinnedGitSourceAuthority::for_test(root, "unused", ZERO_LIMIT).is_err());
    assert!(
        super::PinnedGitSourceAuthority::for_test(root, "unused", MAX_OBJECT_BYTES + 1).is_err()
    );
}

#[test]
fn actual_fixed_checkout_authenticates_cargo_lock_from_the_pinned_object_chain()
-> Result<(), String> {
    let root = super::super::fixed_reference_root()?;
    PinnedGitSourceAuthority::production(root)?.verify_checkout_file(root, "Cargo.lock")
}

#[path = "directory_authority_tests.rs"]
mod directory_authority_tests;
#[path = "directory_limit_tests.rs"]
mod directory_limit_tests;
#[path = "directory_test_fixture.rs"]
mod directory_test_fixture;
#[path = "object_authority_tests.rs"]
mod object_authority_tests;
#[path = "object_fixture.rs"]
mod object_fixture;
#[path = "object_integrity_tests.rs"]
mod object_integrity_tests;
#[path = "packed_authority_tests.rs"]
mod packed_authority_tests;
#[path = "packed_fixture.rs"]
mod packed_fixture;
#[path = "path_policy_tests.rs"]
mod path_policy_tests;
