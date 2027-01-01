use std::collections::BTreeSet;

use super::super::fingerprint::sha256_hex;
use super::super::fixed_reference::SdkSourceRoot;
use super::syntax_sites::{BranchSyntaxIndex, SourceSiteKey};

const CASES: [(&str, &[&str]); 3] = [
    (
        "crates/katana-ui/src/app/action/process_groups.rs",
        &[
            "impl::handle_action_create_tab_group",
            "impl::handle_action_add_tabs_to_group",
        ],
    ),
    (
        "crates/katana-ui/src/app/action/process_group_lifecycle.rs",
        &[
            "impl::handle_action_close_tab_group",
            "impl::handle_action_toggle_collapse_tab_group",
        ],
    ),
    (
        "crates/katana-ui/src/app/action/process_reorder.rs",
        &[
            "impl::handle_action_reorder_document",
            "impl::reorder_documents_same_pos",
        ],
    ),
];

fn source_sites(
    sdk: &SdkSourceRoot,
    path: &str,
) -> Result<(String, BTreeSet<SourceSiteKey>), String> {
    let bytes = sdk.read(path)?;
    let source = std::str::from_utf8(&bytes)
        .map_err(|error| format!("tab-operation source is not UTF-8: {path}: {error}"))?;
    let file = syn::parse_file(source)
        .map_err(|error| format!("tab-operation source parse failed: {path}: {error}"))?;
    let index = BranchSyntaxIndex::from_file(&file)
        .map_err(|error| format!("tab-operation site index failed: {path}: {error}"))?;
    Ok((sha256_hex(&bytes), index.source_sites()))
}

fn assert_guard_sites(path: &str, sites: &BTreeSet<SourceSiteKey>, symbols: &[&str]) {
    for symbol in symbols {
        assert!(
            sites
                .iter()
                .any(|site| site.kind == "if" && site.symbol == *symbol),
            "missing real tab-operation guard site: path={path} symbol={symbol}"
        );
    }
}

fn emit_sites(path: &str, sha: &str, sites: &BTreeSet<SourceSiteKey>) {
    for site in sites {
        let (start_line, start_column, end_line, end_column) = site.span;
        let label = site.label.as_deref().unwrap_or("-");
        println!(
            "tab-operation-candidate\t{path}\t{sha}\t{}\t{}\t{start_line}:{start_column}-{end_line}:{end_column}\t{label}",
            site.symbol, site.kind
        );
    }
}

#[test]
fn pinned_tab_operation_branch_candidates_have_expected_guards() -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    for (path, symbols) in CASES {
        let (sha, sites) = source_sites(&sdk, path)?;
        assert_guard_sites(path, &sites, symbols);
        emit_sites(path, &sha, &sites);
    }
    Ok(())
}
