use super::super::{
    super::model::{Candidate, Catalog, FileIdentity, RequirementRow},
    model::Role,
};
use super::{
    identity,
    role_contract::{self, CheckerRoleContract},
    typed_facts::TypedFacts,
};
use serde::{Deserialize, Serialize};

#[path = "projection/occurrence.rs"]
mod occurrence;
#[path = "projection/target_validation.rs"]
mod target_validation;
use target_validation::validate_target;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MemberView {
    pub(super) rows: Vec<MemberRow>,
}

impl MemberView {
    pub(super) fn has_unreviewed_occurrences(&self) -> bool {
        self.rows
            .iter()
            .flat_map(|row| &row.occurrences)
            .any(|item| {
                matches!(
                    item.membership_state,
                    MembershipState::SourceOnly | MembershipState::Open
                )
            })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MemberRow {
    pub(super) source_row: RequirementRow,
    pub(super) row_identity: String,
    pub(super) occurrences: Vec<MemberOccurrence>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MemberOccurrence {
    pub(super) ordinal: usize,
    pub(super) occurrence_identity: String,
    pub(super) ordered_candidate_set_sha256: String,
    pub(super) candidate_identities: Vec<String>,
    pub(super) membership_state: MembershipState,
    pub(super) targets: Vec<Target>,
    pub(super) open_obligations: Vec<String>,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum MembershipState {
    SourceOnly,
    RoleContractBound,
    ReferenceSeparator,
    ReferenceQualifier,
    Open,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "kind", deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Target {
    File {
        role: Role,
        identity: FileIdentity,
    },
    SearchActionRoute {
        role: Role,
        identity: Box<super::search_routes::SearchRouteFact>,
        identity_sha256: String,
    },
    LineRange {
        role: Role,
        identity: super::super::super::model::FileLineRangeIdentity,
    },
    Local {
        role: Role,
        candidate_index: usize,
        identity: Box<Candidate>,
        identity_sha256: String,
    },
    Typed {
        role: Role,
        identity: Box<super::typed_facts::TypedIdentity>,
        identity_sha256: String,
    },
}

pub(super) fn build(
    refs: &Catalog,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<MemberView, String> {
    role_contract::verify_with_facts(contract, typed, refs)?;
    let mut rows = Vec::new();
    let mut consumed_entries = 0usize;
    for row in &refs.rows {
        let mut occurrences = Vec::new();
        for o in &row.occurrences {
            let (member, consumed) = occurrence::build(row, o, typed, contract)?;
            consumed_entries += consumed;
            occurrences.push(member);
        }
        rows.push(MemberRow {
            source_row: row.clone(),
            row_identity: identity::digest("kle.stage-b.row-full-identity.v1", row)?,
            occurrences,
        });
    }
    if consumed_entries != contract.entries.len() {
        return Err("checker role entries contain unmatched full occurrences".into());
    }
    Ok(MemberView { rows })
}

#[cfg(test)]
mod target_tests {
    use super::super::model::CanonicalMembershipCatalog;
    use super::*;
    use crate::source_closure::requirement_reference_catalog::model::Occurrence;
    use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::{
        CanonicalMembershipEvidence, ValidationContext, tests::OpenFixture,
    };
    #[test]
    fn actual_replace_candidates_reject_role_inversion_or_full_identity_drift_without_eligible_ledger()
    -> Result<(), String> {
        let context = ValidationContext::new()?;
        let fixture = OpenFixture::load(&context)?;
        let CanonicalMembershipEvidence::Captured { catalog } =
            &fixture.binding.semantic_memberships
        else {
            return Err("capture missing".into());
        };
        for id in ["replace.current", "replace.all"] {
            assert_row_candidates(catalog, id)?;
        }
        Ok(())
    }

    fn assert_row_candidates(catalog: &CanonicalMembershipCatalog, id: &str) -> Result<(), String> {
        let row = catalog
            .references
            .rows
            .iter()
            .find(|r| r.requirement_id == id)
            .ok_or("Replace row missing")?;
        let occurrences = row
            .occurrences
            .iter()
            .filter(|o| o.content.ends_with("DocumentEditOps::handle_replace_text"))
            .collect::<Vec<_>>();
        assert_eq!(occurrences.len(), 1);
        for occurrence in occurrences {
            assert_eq!(occurrence.candidates.len(), 2);
            for (candidate_index, candidate) in occurrence.candidates.iter().enumerate() {
                assert_candidate(catalog, row, occurrence, candidate_index, candidate)?;
            }
        }
        Ok(())
    }

    fn assert_candidate(
        catalog: &CanonicalMembershipCatalog,
        row: &RequirementRow,
        occurrence: &Occurrence,
        candidate_index: usize,
        candidate: &Candidate,
    ) -> Result<(), String> {
        let role = super::super::super::identity::role(candidate);
        let mut target = Target::Local {
            role,
            candidate_index,
            identity: Box::new(candidate.clone()),
            identity_sha256: identity::digest("kle.stage-b.local-full-identity.v1", candidate)?,
        };
        validate_target(&target, row, occurrence, &catalog.typed_facts)?;
        if let Target::Local { role: changed, .. } = &mut target {
            *changed = if role == Role::Signature {
                Role::Implementation
            } else {
                Role::Signature
            };
        }
        assert!(validate_target(&target, row, occurrence, &catalog.typed_facts).is_err());
        if let Target::Local {
            role: changed,
            identity: changed_identity,
            ..
        } = &mut target
        {
            *changed = role;
            changed_identity.owner_paths.clear();
        }
        assert!(validate_target(&target, row, occurrence, &catalog.typed_facts).is_err());
        Ok(())
    }
}
