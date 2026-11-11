use super::*;

const REVIEWED_OCCURRENCES: usize = 21;
const REVIEWED_LOCAL_SYMBOLS: usize = 21;
const REVIEWED_VIEW_FIXTURE_REFERENCES: usize = 20;

#[test]
fn checker_requires_the_pinned_role_contract() -> Result<(), String> {
    let original = super::super::role_contract::checker_owned();
    super::super::role_contract::verify(&original)?;
    assert_eq!(original.entries.len(), REVIEWED_OCCURRENCES);
    let mut value = serde_json::to_value(&original).map_err(|e| e.to_string())?;
    value["reviewed"] = serde_json::json!(true);
    assert!(
        serde_json::from_value::<super::super::role_contract::CheckerRoleContract>(value).is_err()
    );
    let mut changed = original;
    changed.entries.clear();
    assert!(super::super::role_contract::verify(&changed).is_err());
    changed.fixed_revision = "different".into();
    assert!(super::super::role_contract::verify(&changed).is_err());
    Ok(())
}

#[test]
fn reviewed_file_and_symbol_references_bind_without_claiming_execution() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let catalog = captured(&fixture.binding.semantic_memberships)?;
    let occurrences = catalog
        .membership_view
        .rows
        .iter()
        .flat_map(|row| &row.occurrences);
    let bound = occurrences
        .filter(|item| {
            matches!(
                item.membership_state,
                super::super::projection::MembershipState::RoleContractBound
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        bound.len(),
        REVIEWED_OCCURRENCES + REVIEWED_LOCAL_SYMBOLS + REVIEWED_VIEW_FIXTURE_REFERENCES
    );
    assert_eq!(
        bound
            .iter()
            .filter(|item| {
                item.targets
                    .iter()
                    .any(|target| matches!(target, super::super::projection::Target::Local { .. }))
            })
            .count(),
        REVIEWED_LOCAL_SYMBOLS
    );
    assert!(bound.iter().all(|item| {
        item.open_obligations
            .iter()
            .any(|value| value == "behavior_and_execution_not_proven")
    }));
    assert!(catalog.diagnostic_only && !catalog.execution_performed && !catalog.passing_claimed);
    Ok(())
}

#[test]
fn fully_formed_external_role_entry_cannot_self_authorize() -> Result<(), String> {
    use super::super::{identity, projection::Target, role_contract::RoleEntry};

    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let catalog = captured(&fixture.binding.semantic_memberships)?;
    let (row, occurrence) = catalog
        .references
        .rows
        .iter()
        .find_map(|row| {
            row.occurrences
                .iter()
                .find(|occurrence| occurrence.candidates.len() == 1)
                .map(|occurrence| (row, occurrence))
        })
        .ok_or("fixture has no uniquely identified local candidate")?;
    let candidate = &occurrence.candidates[0];
    let candidate_set =
        identity::digest("kle.stage-b.ordered-candidates.v1", &occurrence.candidates)?;
    let target = Target::Local {
        role: super::super::super::identity::role(candidate),
        candidate_index: 0,
        identity: Box::new(candidate.clone()),
        identity_sha256: identity::digest("kle.stage-b.local-full-identity.v1", candidate)?,
    };
    let mut external = super::super::role_contract::checker_owned();
    external.entries.push(RoleEntry {
        row_identity: identity::digest("kle.stage-b.row-full-identity.v1", row)?,
        requirement_id: row.requirement_id.clone(),
        occurrence_identity: identity::digest(
            "kle.stage-b.occurrence-full-identity.v1",
            occurrence,
        )?,
        ordinal: occurrence.ordinal,
        ordered_candidate_set_sha256: candidate_set,
        expected_candidates: occurrence.candidates.clone(),
        targets: vec![target],
    });

    assert!(super::super::role_contract::verify(&external).is_err());
    Ok(())
}

#[test]
fn unreviewed_replace_occurrences_keep_both_trait_and_impl_open() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let c = captured(&f.binding.semantic_memberships)?;
    let mut ambiguous = 0;
    for row in &c.references.rows {
        for occurrence in &row.occurrences {
            if occurrence.candidates.len() > 1 {
                ambiguous += 1;
                let view = c
                    .membership_view
                    .rows
                    .iter()
                    .find(|r| r.source_row.requirement_id == row.requirement_id)
                    .ok_or("row lost")?
                    .occurrences
                    .iter()
                    .find(|o| o.ordinal == occurrence.ordinal)
                    .ok_or("occurrence lost")?;
                assert_eq!(view.candidate_identities.len(), occurrence.candidates.len());
                assert!(!matches!(
                    view.membership_state,
                    super::super::projection::MembershipState::RoleContractBound
                ));
                assert!(
                    view.open_obligations
                        .iter()
                        .any(|s| s == "reviewed_selection_absent")
                );
            }
        }
    }
    assert!(ambiguous > 0);
    Ok(())
}
