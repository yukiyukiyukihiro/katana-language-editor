use super::test_support::from_sources;
use crate::source_closure::{
    branch_catalog::scope_evidence::BranchScopeEvidence,
    fingerprint::sha256_hex,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    operational_input::FIXED_KATANA_REVISION,
    operational_process::git_output,
};

#[test]
fn authenticates_real_files_including_branchless_files() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(root)?;
    let path = "crates/katana-ui/src/widgets/toggle/ui.rs";
    let branchless = "crates/katana-ui/src/widgets/toggle/types.rs";
    let bytes = git_output(root, &["show", &format!("{FIXED_KATANA_REVISION}:{path}")])?;
    let branchless_bytes = git_output(
        root,
        &["show", &format!("{FIXED_KATANA_REVISION}:{branchless}")],
    )?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let branchless_text =
        std::str::from_utf8(&branchless_bytes).map_err(|error| error.to_string())?;
    let (fixture, state) = from_sources(root, &[(path, text), (branchless, branchless_text)])?;
    let evidence = BranchScopeEvidence::capture(
        &fixture.source,
        &fixture.bytes,
        &fixture.branches,
        &state,
        root,
    )?;
    evidence.validate(&fixture.source, &fixture.bytes, &fixture.branches)?;
    evidence.validate_sdk_authenticated(
        &fixture.source,
        &fixture.bytes,
        &fixture.branches,
        &sdk,
    )?;
    Ok(())
}

#[test]
fn self_consistent_modified_catalog_is_rejected_by_sdk_bytes() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(root)?;
    let path = "crates/katana-ui/src/widgets/toggle/ui.rs";
    let bytes = git_output(root, &["show", &format!("{FIXED_KATANA_REVISION}:{path}")])?;
    let branchless = "crates/katana-ui/src/widgets/toggle/types.rs";
    let aliases = crate::source_closure::source_requirement_alias_ledger::
        RequirementSourceAliasLedger::verified_alias_entries()?;
    assert!(
        aliases.iter().all(|entry| entry.source_path != branchless),
        "forged source must remain outside the verified alias ledger"
    );
    let branchless_bytes = git_output(
        root,
        &["show", &format!("{FIXED_KATANA_REVISION}:{branchless}")],
    )?;
    let original = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let branchless_text =
        std::str::from_utf8(&branchless_bytes).map_err(|error| error.to_string())?;
    let (fixture, state) = from_sources(root, &[(path, original), (branchless, branchless_text)])?;
    let mut evidence = BranchScopeEvidence::capture(
        &fixture.source,
        &fixture.bytes,
        &fixture.branches,
        &state,
        root,
    )?;
    let BranchScopeEvidence::Captured { catalog } = &mut evidence else {
        return Err("fixed source capture did not produce a catalog".into());
    };
    let file = catalog
        .files
        .iter_mut()
        .find(|file| file.path == branchless)
        .ok_or("target source absent from captured catalog")?;
    file.source_utf8
        .push_str("\r\n/* coherent forged source: 日本語 ⭐️ */\r\n");
    file.sha256 = sha256_hex(file.source_utf8.as_bytes());
    let mut forged_source = fixture.source.clone();
    let forged_source_file = forged_source
        .files
        .iter_mut()
        .find(|file| file.path == branchless)
        .ok_or("target source absent from cloned closure")?;
    forged_source_file.sha256 = file.sha256.clone();
    let forged_bytes = forged_source.publication_bytes()?;
    catalog.source_closure_sha256 = sha256_hex(&forged_bytes);
    evidence.validate(&forged_source, &forged_bytes, &fixture.branches)?;
    let error = evidence
        .validate_sdk_authenticated(&forged_source, &forged_bytes, &fixture.branches, &sdk)
        .err()
        .ok_or("SDK accepted self-consistent modified source bytes")?;
    assert!(
        error.contains("SDK-authenticated source differs"),
        "{error}"
    );
    Ok(())
}

#[test]
fn sdk_validation_rejects_not_captured_scopes() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(root)?;
    let evidence = BranchScopeEvidence::NotCaptured {
        reason: "scope authority omitted".into(),
    };
    let fixture = super::test_support::fixture()?;
    let error = evidence
        .validate_sdk_authenticated(&fixture.source, &fixture.bytes, &fixture.branches, &sdk)
        .err()
        .ok_or("SDK validation accepted NotCaptured branch scopes")?;
    assert_eq!(error, "branch scopes were not captured");
    Ok(())
}
