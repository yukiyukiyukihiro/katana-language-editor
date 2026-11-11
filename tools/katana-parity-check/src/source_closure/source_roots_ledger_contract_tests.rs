use std::collections::BTreeSet;
use std::fs;

use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

use super::fixed_reference::SdkSourceRoot;
use super::source_requirements_ledger::SourceRequirementsLedger;
use super::source_roots_ledger::{
    validate_documented_directories, validate_documented_file_roots, validate_documented_paths,
};

const SOURCE_UNIVERSE: &str =
    include_str!("../../../../docs/v0-1-0-katana-editor-source-universe.md");
const ROOT_MANIFEST: &str = include_str!("../../../../docs/v0-1-0-source-closure-roots.json");
const REQUIREMENTS: &str = include_str!("../../../../docs/v0-1-0-editor-requirements.md");
const WORKSPACE_SEARCH_PATHS: [&str; 9] = [
    "crates/katana-core/src/search/mod.rs",
    "crates/katana-core/src/search/types.rs",
    "crates/katana-core/src/workspace/mod.rs",
    "crates/katana-core/src/workspace/types.rs",
    "crates/katana-ui/src/shell_logic/mod.rs",
    "crates/katana-ui/src/shell_logic/logic.rs",
    "crates/katana-ui/src/app/document_scroll.rs",
    "crates/katana-ui/src/app/image_document.rs",
    "crates/katana-ui/src/shell_ui/mod.rs",
];

#[test]
fn checked_in_file_roots_are_all_documented_source_routes() -> Result<(), Box<dyn std::error::Error>>
{
    let manifest: serde_json::Value = serde_json::from_str(ROOT_MANIFEST)?;
    let roots = manifest["file_roots"]
        .as_array()
        .ok_or("source-root manifest file_roots is missing")?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or("source-root manifest file root is not a string")
        })
        .collect::<Result<Vec<_>, _>>()?;

    validate_documented_file_roots(SOURCE_UNIVERSE.as_bytes(), &roots)?;
    Ok(())
}

#[test]
fn checked_in_directory_roots_cover_every_documented_complete_directory()
-> Result<(), Box<dyn std::error::Error>> {
    let manifest: serde_json::Value = serde_json::from_str(ROOT_MANIFEST)?;
    let roots = manifest["directory_roots"]
        .as_array()
        .ok_or("source-root manifest directory_roots is missing")?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or("source-root manifest directory root is not a string")
        })
        .collect::<Result<Vec<_>, _>>()?;

    validate_documented_directories(SOURCE_UNIVERSE.as_bytes(), &roots)?;
    Ok(())
}

#[test]
fn checked_in_source_universe_covers_every_editor_requirement_source()
-> Result<(), Box<dyn std::error::Error>> {
    SourceRequirementsLedger::validate_coverage(
        REQUIREMENTS.as_bytes(),
        SOURCE_UNIVERSE.as_bytes(),
    )?;
    Ok(())
}

#[test]
fn checked_in_root_manifest_uses_the_source_universe_sha256_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let manifest: serde_json::Value = serde_json::from_str(ROOT_MANIFEST)?;
    let actual = manifest["source_universe_sha256"]
        .as_str()
        .ok_or("source-root manifest source_universe_sha256 is missing")?;
    assert_eq!(
        actual,
        super::fingerprint::sha256_hex(SOURCE_UNIVERSE.as_bytes())
    );
    Ok(())
}

#[test]
fn undocumented_file_root_is_rejected() {
    assert!(matches!(
        validate_documented_file_roots(
            b"# KatanA Editor Source Universe\n",
            &["crates/katana-ui/src/app/untracked.rs".to_string()],
        ),
        Err(error) if error.contains("contains undocumented file root")
    ));
}

#[test]
fn workspace_search_requirement_sources_are_closure_roots() -> Result<(), Box<dyn std::error::Error>>
{
    let manifest: serde_json::Value = serde_json::from_str(ROOT_MANIFEST)?;
    let file_roots = manifest["file_roots"]
        .as_array()
        .ok_or("source-root manifest file_roots is missing")?;
    let directory_roots = manifest["directory_roots"]
        .as_array()
        .ok_or("source-root manifest directory_roots is missing")?;
    let modal = "crates/katana-ui/src/views/modals/search.rs";
    let tabs = "crates/katana-ui/src/views/modals/search_tabs";

    assert!(REQUIREMENTS.contains(modal));
    assert!(REQUIREMENTS.contains("views/modals/search_tabs/filename_tab.rs"));
    assert!(REQUIREMENTS.contains("views/modals/search_tabs/md_tab.rs"));
    assert!(SOURCE_UNIVERSE.contains(modal));
    assert!(SOURCE_UNIVERSE.contains("views/modals/search_tabs/**"));
    assert!(file_roots.iter().any(|root| root.as_str() == Some(modal)));
    assert!(
        directory_roots
            .iter()
            .any(|root| root.as_str() == Some(tabs))
    );
    Ok(())
}

/* WHY: 文書上の参照だけで実在を代用せず、固定SDKが認証したsourceを構文まで受理する。 */
#[test]
fn workspace_search_roots_are_documented_and_sdk_authenticated()
-> Result<(), Box<dyn std::error::Error>> {
    let manifest: serde_json::Value = serde_json::from_str(ROOT_MANIFEST)?;
    let file_roots = manifest["file_roots"]
        .as_array()
        .ok_or("source-root manifest file_roots is missing")?;
    let sdk = SdkSourceRoot::open_default()?;

    for path in WORKSPACE_SEARCH_PATHS {
        assert!(REQUIREMENTS.contains(path), "requirement omits {path}");
        assert!(
            SOURCE_UNIVERSE.contains(path),
            "source universe omits {path}"
        );
        assert!(
            file_roots.iter().any(|root| root.as_str() == Some(path)),
            "file_roots omits exact path {path}"
        );
        let bytes = sdk.read(path)?;
        syn::parse_file(std::str::from_utf8(&bytes)?)?;
    }
    Ok(())
}

/* WHY: 実ファイルを残して解決集合だけを欠かし、台帳validatorの欠落拒否を単体回帰にする。 */
#[test]
fn documented_workspace_search_paths_reject_each_resolved_path_omission()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = FixtureBuilder::root()?;
    let paths = WORKSPACE_SEARCH_PATHS
        .into_iter()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();

    for path in &paths {
        let file = fixture.path().join(path);
        fs::create_dir_all(file.parent().ok_or("fixture source has no parent")?)?;
        fs::write(&file, "pub struct SourceRootFixture;\n")?;
        assert!(file.is_file(), "fixture source is not a file: {path}");
    }
    validate_documented_paths(SOURCE_UNIVERSE.as_bytes(), fixture.path(), &paths)?;

    for missing in &paths {
        let mut incomplete = paths.clone();
        assert!(incomplete.remove(missing));
        assert!(
            matches!(
                validate_documented_paths(
                    SOURCE_UNIVERSE.as_bytes(), fixture.path(), &incomplete
                ),
                Err(error) if error.contains(missing)
            ),
            "validator did not identify omitted path {missing}"
        );
    }
    Ok(())
}
