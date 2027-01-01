use super::{VerifiedCheckout, sha256_hex};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::{
    fixed_reference::create_test_fixed_reference_checkout,
    operational_input::FIXED_KATANA_REVISION, operational_process::git_output,
};

#[test]
fn fixed_bytes_match_git_and_every_recheck_detects_mutation()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = FixtureBuilder::root()?;
    let root = temp.path().join("reference");
    create_test_fixed_reference_checkout(&root)?;
    let root = root.canonicalize()?;
    let checkout = VerifiedCheckout::open(&root)?;
    for relative in ["Cargo.toml", "Cargo.lock"] {
        let object = format!("{FIXED_KATANA_REVISION}:{relative}");
        let expected = git_output(&root, &["cat-file", "blob", &object])?;
        let hash = sha256_hex(&expected);
        assert_eq!(checkout.read_checked(relative)?, expected);
        checkout.verify_digest(relative, &hash)?;
        assert!(checkout.verify_digest(relative, "stale").is_err());

        let mut modified = expected.clone();
        let first = modified.first_mut().ok_or("empty reference")?;
        *first ^= 1;
        let path = root.join(relative);
        std::fs::write(&path, &modified)?;
        assert!(checkout.read_checked(relative).is_err());
        assert!(
            checkout
                .verify_digest(relative, &sha256_hex(&modified))
                .is_err()
        );
        std::fs::write(path, expected)?;
        checkout.verify_digest(relative, &hash)?;
    }
    Ok(())
}
