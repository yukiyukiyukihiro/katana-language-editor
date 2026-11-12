use super::*;
use crate::source_closure::{
    ast_scan::SourceClosureVisitor,
    fingerprint::sha256_hex,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    scan_state::ScanState,
};

#[test]
fn pinned_document_search_toggle_matches_both_branches_of_its_actual_dispatch() -> Result<(), String>
{
    let root = fixed_reference_root()?;
    let sdk = SdkSourceRoot::open(root)?;
    let digests = PINS
        .iter()
        .map(|(path, _)| Ok(((*path).to_owned(), sha256_hex(&sdk.read(path)?))))
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    let source = String::from_utf8(sdk.read(DISPATCH)?).map_err(|error| error.to_string())?;
    let syntax = syn::parse_file(&source).map_err(|error| error.to_string())?;
    let mut state = ScanState::default();
    SourceClosureVisitor::new(
        root,
        &root.join(DISPATCH),
        DISPATCH,
        &mut state,
        &mut Vec::new(),
    )
    .scan_file(&syntax);
    let arm = state
        .dispatch_arms
        .iter()
        .find(|arm| arm.action_variant == "ToggleDocSearch")
        .ok_or("fixed document search toggle dispatch not found")?;
    assert!(proves_toggle(arm, &digests), "{arm:?}");
    let mut changed = arm.clone();
    changed.handler_call_facts.pop();
    assert!(!proves_toggle(&changed, &digests));
    assert!(!proves_toggle(arm, &BTreeMap::new()));
    Ok(())
}

#[test]
fn query_relay_only_belongs_to_the_document_search_toggle() {
    let mut fact = SourceActionFact {
        path: DISPATCH.into(),
        sha256: DISPATCH_SHA.into(),
        span: QUERY_RELAY.into(),
    };
    let action = "DocSearchQueryChanged";
    assert!(accepts_requirement(
        action,
        &fact,
        "preview.side-rail.search-toggle"
    ));
    assert!(!accepts_requirement(
        action,
        &fact,
        "view.scroll-sync.enable"
    ));
    fact.sha256.clear();
    assert!(accepts_requirement(
        action,
        &fact,
        "view.scroll-sync.enable"
    ));
}
