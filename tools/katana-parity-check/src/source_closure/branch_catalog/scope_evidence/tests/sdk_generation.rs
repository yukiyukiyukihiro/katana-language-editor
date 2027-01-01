use std::path::Path;

use gix_object::Write;

use crate::{
    capability_manifest::capability_manifest_test_fixtures::FixtureBuilder,
    source_closure::{
        branch_catalog::scope_evidence::BranchScopeEvidence,
        fingerprint::sha256_hex,
        fixed_reference::{self, SdkSourceRoot},
        operational_input::FIXED_KATANA_REVISION,
        operational_process::git_output,
    },
    system::ProcessService,
};

use super::test_support::from_sources;

fn checked_git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = ProcessService::create_command("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("start native Git command: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "native Git command failed ({args:?}): {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(output.stdout)
}

#[test]
fn generation_ignores_native_git_replace_in_owned_fixed_clone() -> Result<(), String> {
    let canonical_root = fixed_reference::fixed_reference_root()?;
    let original_sdk = SdkSourceRoot::open(canonical_root)?;
    let path = "crates/katana-ui/src/widgets/toggle/ui.rs";
    let bytes = original_sdk.read(path)?;
    let source_text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    let (fixture, state) = from_sources(canonical_root, &[(path, source_text)])?;

    let holder = FixtureBuilder::root()?;
    let owned_root = holder.path().join("owned-fixed-clone");
    fixed_reference::create_test_fixed_reference_checkout(&owned_root)?;

    let odb = gix_odb::at_opts(
        owned_root.join(".git/objects"),
        gix_hash::Kind::Sha1,
        std::iter::empty(),
        gix_odb::store::init::Options {
            current_dir: Some(owned_root.clone()),
            use_multi_pack_index: false,
            ..gix_odb::store::init::Options::default()
        },
    )
    .map_err(|error| error.to_string())?;
    let empty_tree = odb
        .write(&gix_object::Tree {
            entries: Vec::new(),
        })
        .map_err(|error| error.to_string())?;
    let fake_commit = odb
        .write(&gix_object::Commit {
            tree: empty_tree,
            parents: Default::default(),
            author: Default::default(),
            committer: Default::default(),
            encoding: None,
            message: b"empty replacement commit".to_vec().into(),
            extra_headers: Vec::new(),
        })
        .map_err(|error| error.to_string())?;
    drop(odb);

    checked_git(
        &owned_root,
        &["replace", FIXED_KATANA_REVISION, &fake_commit.to_string()],
    )?;
    let old_generation = git_output(
        &owned_root,
        &["show", &format!("{FIXED_KATANA_REVISION}:{path}")],
    );
    assert!(
        old_generation.is_err(),
        "replacement commit should make native git show reject the fixed source path"
    );

    let evidence = BranchScopeEvidence::capture(
        &fixture.source,
        &fixture.bytes,
        &fixture.branches,
        &state,
        &owned_root,
    )?;
    let BranchScopeEvidence::Captured { catalog } = evidence else {
        return Err("capture did not produce branch scope evidence".into());
    };
    let captured = catalog
        .files
        .iter()
        .find(|file| file.path == path)
        .ok_or("captured SDK source missing")?;
    assert_eq!(captured.source_utf8.as_bytes(), bytes);
    assert_eq!(captured.sha256, sha256_hex(&bytes));

    let replaced_show = checked_git(
        &owned_root,
        &["show", &format!("{FIXED_KATANA_REVISION}:{path}")],
    );
    assert!(replaced_show.is_err());
    Ok(())
}
