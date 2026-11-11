use std::collections::{BTreeSet, VecDeque};
use std::fs;

use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::actual_reference::ActualReferenceVerifier;
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::fixed_reference::create_test_fixed_reference_checkout;
use crate::source_closure::generator::{DEFAULT_SEED_PATH, operational_fixture};
use crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier;
use crate::source_closure::scan_state::ScanState;

/* WHY: 検証済みcheckoutをbind後に偽装し、scannerが固定SDK bytesを読む契約を直接検査する。 */
#[test]
fn source_scans_fixed_sdk_bytes_after_owned_checkout_seed_is_forged() -> Result<(), String> {
    let input_fixture = operational_fixture("sdk-bytes-scan").map_err(|error| error.to_string())?;
    let fixed_bytes = fs::read(input_fixture.katana_root.join(DEFAULT_SEED_PATH))
        .map_err(|error| format!("fixed seed read failed: {error}"))?;
    let expected_sha256 = sha256_hex(&fixed_bytes);
    let loaded = SourceClosureInputLoaderVerifier::load(&input_fixture.input_json);
    let input_cleanup = fs::remove_dir_all(&input_fixture.root)
        .map_err(|error| format!("input fixture cleanup failed: {error}"));
    let verified = loaded?;
    input_cleanup?;

    let owned_root = FixtureBuilder::root()?;
    let checkout = owned_root.path().join("katana");
    create_test_fixed_reference_checkout(&checkout)?;
    let canonical_root = checkout
        .canonicalize()
        .map_err(|error| format!("owned checkout canonicalize failed: {error}"))?;
    let binding = ActualReferenceVerifier::bind(&verified, &canonical_root)?;
    let forged_seed = canonical_root.join(DEFAULT_SEED_PATH);
    fs::write(
        &forged_seed,
        "pub fn forged_source_sentinel(){if true{return;}}\n",
    )
    .map_err(|error| format!("owned seed forgery failed: {error}"))?;
    let state = scan_forged_sdk_seed(&binding, forged_seed)?;
    assert_sdk_scan_uses_fixed_bytes(&state, &expected_sha256);
    drop(binding);
    drop(owned_root);
    Ok(())
}

fn scan_forged_sdk_seed(
    binding: &crate::source_closure::actual_reference::ActualReferenceBinding<'_>,
    forged_seed: std::path::PathBuf,
) -> Result<ScanState, String> {
    let mut state = ScanState::default();
    let result = super::source(
        binding,
        forged_seed,
        &mut state,
        &mut VecDeque::new(),
        &mut BTreeSet::new(),
    );
    assert!(result.is_ok(), "SDK-backed scan failed: {result:?}");
    Ok(state)
}

fn assert_sdk_scan_uses_fixed_bytes(state: &ScanState, expected_sha256: &str) {
    assert_eq!(state.files[DEFAULT_SEED_PATH].sha256, expected_sha256);
    assert!(state.edges.iter().any(|edge| {
        edge.from_file == DEFAULT_SEED_PATH
            && edge.kind == "module"
            && edge.to_path.as_deref() == Some("crates/katana-ui/src/widgets/toggle/types.rs")
    }));
    assert!(state.edges.iter().any(|edge| {
        edge.from_file == DEFAULT_SEED_PATH
            && edge.kind == "module"
            && edge.to_path.as_deref() == Some("crates/katana-ui/src/widgets/toggle/ui.rs")
    }));
    assert!(!state.edges.iter().any(|edge| {
        edge.from_symbol == "forged_source_sentinel"
            || edge.to_symbol.as_deref() == Some("forged_source_sentinel")
    }));
}
