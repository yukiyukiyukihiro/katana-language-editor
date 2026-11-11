use super::super::projection::MembershipState;
use super::*;

#[test]
fn pure_view_preserves_every_row_occurrence_branchless_open_and_candidate_order()
-> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let before = super::super::validation_context::observed_decodes();
    super::super::validate_view(&f.binding.semantic_memberships)?;
    let c = captured(&f.binding.semantic_memberships)?;
    assert_eq!(c.membership_view.rows.len(), 145);
    assert_projection_occurrences(c);
    assert_uncaptured_dependency_qualifiers_are_open(c)?;
    let leafs = f.binding.project_leafs(&f.branches)?;
    assert_eq!(leafs.len(), f.binding.structured.candidates.len());
    assert_eq!(before, super::super::validation_context::observed_decodes());
    let mut changed = f.binding.semantic_memberships.clone();
    let CanonicalMembershipEvidence::Captured { catalog } = &mut changed else {
        return Err("capture missing".into());
    };
    catalog.membership_view.rows.pop();
    assert!(super::super::validate_view(&changed).is_err());
    Ok(())
}

#[test]
fn an_open_capture_cannot_claim_the_complete_reviewed_replace_inventory() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let mut fixture = OpenFixture::load(&context)?;
    let CanonicalMembershipEvidence::Captured { catalog } =
        &mut fixture.binding.semantic_memberships
    else {
        return Err("capture missing".into());
    };
    assert!(
        catalog
            .typed_facts
            .replace_route_source_tree_sha256
            .is_none()
    );
    catalog.typed_facts.replace_route_source_tree_sha256 =
        Some(crate::source_closure::user_mandated_replace_route::REVIEWED_TREE_SHA256.into());
    let error = super::super::validate_view(&fixture.binding.semantic_memberships).err();
    assert!(error.is_some_and(|message| message.contains("Replace inventory")));
    Ok(())
}

fn assert_projection_occurrences(c: &super::super::model::CanonicalMembershipCatalog) {
    let mut separators = 0;
    for (row, view) in c.references.rows.iter().zip(&c.membership_view.rows) {
        assert_eq!(row, &view.source_row);
        assert_eq!(row.occurrences.len(), view.occurrences.len());
        for (o, m) in row.occurrences.iter().zip(&view.occurrences) {
            assert_eq!(o.candidates.len(), m.candidate_identities.len());
            if matches!(m.membership_state, MembershipState::ReferenceSeparator) {
                assert!(m.targets.is_empty() && m.open_obligations.is_empty());
                assert!(matches!(o.raw.as_str(), "," | ";"));
                assert!(!o.unresolved.is_empty());
                separators += 1;
            } else if matches!(m.membership_state, MembershipState::ReferenceQualifier) {
                assert_eq!(
                    row.requirement_id,
                    "workspace-search.markdown-history-family"
                );
                assert!(m.targets.is_empty() && m.open_obligations.is_empty());
                assert!(!o.unresolved.is_empty());
            } else {
                assert!(!m.open_obligations.is_empty());
            }
        }
    }
    assert!(separators > 0);
}

fn assert_uncaptured_dependency_qualifiers_are_open(
    catalog: &super::super::model::CanonicalMembershipCatalog,
) -> Result<(), String> {
    let row = catalog
        .membership_view
        .rows
        .iter()
        .find(|row| row.source_row.requirement_id == "text.ime-preedit")
        .ok_or("missing preedit source row")?;
    let names = row
        .source_row
        .occurrences
        .iter()
        .map(|item| item.content.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        ["locked", "egui::TextEdit", "semantic", "dependency"]
    );
    assert!(
        row.occurrences
            .iter()
            .all(|item| matches!(item.membership_state, MembershipState::Open))
    );
    Ok(())
}
