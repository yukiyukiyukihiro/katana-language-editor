use super::{
    ActionOrigin, ConstructionSite, DefinitionSite, SourceActionRouteCandidate, parse, verify_route,
};
use crate::source_closure::source_action_binding::SourceActionFact;

const SITE: &str = "file=source.rs;symbol=emit;span=katana:source.rs:1:0-1:8;action=AppAction::SelectDocument;style=call";

fn route() -> SourceActionRouteCandidate {
    let fact = SourceActionFact {
        path: "source.rs".into(),
        sha256: "unit-test-only".into(),
        span: "katana:source.rs:1:0-1:8".into(),
    };
    SourceActionRouteCandidate {
        action_variant: "SelectDocument".into(),
        definition: fact.clone(),
        construction: fact.clone(),
        dispatch: fact.clone(),
        dispatch_variant_pattern: fact,
        requirement_binding_ids: vec![],
        branch_span_precision: "unit-test-only".into(),
    }
}

fn origin(sites: Vec<String>) -> ActionOrigin {
    ActionOrigin {
        action_id: "AppAction::SelectDocument".into(),
        definition_span:
            "file=source.rs;symbol=emit;enum_span=enum;variant_span=katana:source.rs:1:0-1:8".into(),
        construction_sites: sites,
        origin_classification: "unit-test-only".into(),
        active_profile_ids: vec![],
        origin_input: None,
        forward_route: vec![],
        kle_leafs: vec![],
        fingerprint: "unit-test-only".into(),
        predecessor_actions: None,
        state_span: None,
        no_renderer_or_shortcut_rationale: None,
    }
}

#[test]
fn action_or_file_tamper_with_unchanged_span_is_error() -> Result<(), String> {
    let route = route();
    verify_route(&route, &origin(vec![SITE.into()]))?;
    for site in [
        SITE.replace(
            "action=AppAction::SelectDocument",
            "action=AppAction::Other",
        ),
        SITE.replace("file=source.rs", "file=other.rs"),
    ] {
        let parsed: ConstructionSite = parse(&site)?;
        assert_eq!(parsed.span, route.construction.span);
        let result = verify_route(&route, &origin(vec![site]));
        assert!(matches!(result, Err(error) if error.contains("action origin differs")));
    }
    Ok(())
}

#[test]
fn identity_fields_cannot_be_combined_across_sites() {
    let sites = vec![
        SITE.replace(
            "action=AppAction::SelectDocument",
            "action=AppAction::Other",
        ),
        SITE.replace("file=source.rs", "file=other.rs"),
    ];
    let result = verify_route(&route(), &origin(sites));
    assert!(matches!(result, Err(error) if error.contains("action origin differs")));
}

#[test]
fn construction_site_requires_one_structured_record() -> Result<(), String> {
    let site: ConstructionSite = parse(SITE)?;
    assert_eq!(site.file, "source.rs");
    assert_eq!(site.span, "katana:source.rs:1:0-1:8");
    assert_eq!(site.action, "AppAction::SelectDocument");
    Ok(())
}

#[test]
fn malformed_missing_duplicate_and_unknown_site_fields_are_errors() {
    for site in [
        SITE.replace(";action=AppAction::SelectDocument", ""),
        format!("{SITE};file=other.rs"),
        format!("{SITE};action=AppAction::Other"),
        format!("{SITE};unknown=value"),
        format!("{SITE};broken"),
        SITE.replace("file=source.rs", "file="),
    ] {
        assert!(parse::<ConstructionSite>(&site).is_err());
    }
}

#[test]
fn definition_site_rejects_conflicting_duplicate_fields() {
    let definition = "file=source.rs;symbol=emit;enum_span=enum;variant_span=variant";
    assert!(parse::<DefinitionSite>(definition).is_ok());
    assert!(parse::<DefinitionSite>(&format!("{definition};file=other.rs")).is_err());
    assert!(parse::<DefinitionSite>(&format!("{definition};variant_span=other")).is_err());
}
