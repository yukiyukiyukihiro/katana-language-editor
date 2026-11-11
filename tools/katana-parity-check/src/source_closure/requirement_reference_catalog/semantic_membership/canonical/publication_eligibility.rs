use super::{identity, model::CanonicalMembershipEvidence};
use crate::source_closure::fingerprint::sha256_hex;

pub(in crate::source_closure) struct ValidatedMembership {
    identity: String,
    errors: Vec<String>,
}
impl ValidatedMembership {
    pub(super) fn not_captured(evidence: &CanonicalMembershipEvidence) -> Result<Self, String> {
        Self::from_verified(evidence)
    }
    pub(super) fn from_verified(evidence: &CanonicalMembershipEvidence) -> Result<Self, String> {
        Ok(Self {
            identity: identity::hash(evidence)?,
            errors: evidence_errors(evidence),
        })
    }
    pub(in crate::source_closure) fn require_identity(
        &self,
        evidence: &CanonicalMembershipEvidence,
    ) -> Result<(), String> {
        if self.identity != sha256_hex(&identity::canonical(evidence)?) {
            return Err(
                "semantic validated membership identity differs from final manifest".into(),
            );
        }
        Ok(())
    }
    pub(in crate::source_closure) fn require_publication(
        &self,
        evidence: &CanonicalMembershipEvidence,
    ) -> Result<(), String> {
        self.require_identity(evidence)?;
        let errors = semantic_publication_errors(self);
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
    pub(in crate::source_closure) fn require_collection_ready(
        &self,
        evidence: &CanonicalMembershipEvidence,
    ) -> Result<(), String> {
        self.require_identity(evidence)?;
        let errors = collection_readiness_errors(evidence);
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
}
pub(in crate::source_closure) fn semantic_publication_errors(
    validated: &ValidatedMembership,
) -> Vec<String> {
    validated.errors.clone()
}

pub(super) fn evidence_errors(evidence: &CanonicalMembershipEvidence) -> Vec<String> {
    evidence_errors_allowing(evidence, false)
}

const COLLECTION_ONLY_OPEN_OBLIGATION: &str = "behavior_and_execution_not_proven";

pub(super) fn collection_obligation_is_allowed(obligation: &str) -> bool {
    obligation == COLLECTION_ONLY_OPEN_OBLIGATION
}

fn collection_readiness_errors(evidence: &CanonicalMembershipEvidence) -> Vec<String> {
    evidence_errors_allowing(evidence, true)
}

fn evidence_errors_allowing(
    evidence: &CanonicalMembershipEvidence,
    allow_collection_only_obligation: bool,
) -> Vec<String> {
    let CanonicalMembershipEvidence::Captured { catalog } = evidence else {
        return vec!["semantic publication denied: semantic_memberships_not_captured".into()];
    };
    let mut errors = Vec::new();
    if let Err(error) = super::role_contract::verify_with_facts(
        &catalog.role_contract,
        &catalog.typed_facts,
        &catalog.references,
    ) {
        errors.push(format!("semantic publication denied: {error}"));
    }
    /* WHY: 契約はcheckerが採用した実identityだけ。未採用の契約は公開許可にならない。 */
    if catalog.role_contract.entries.is_empty()
        || catalog.membership_view.has_unreviewed_occurrences()
    {
        errors.push("semantic publication denied: reviewed_selection_absent".into());
    }
    if has_open_checker_coverage(catalog, allow_collection_only_obligation) {
        errors.push("semantic publication denied: checker_required_coverage_open".into());
    }
    if catalog
        .carry_forward_obligations
        .iter()
        .any(super::carry_forward::CarryForwardObligation::is_open)
    {
        errors.push("semantic publication denied: inherited_unresolved_retained".into());
    }
    errors
}

fn has_open_checker_coverage(
    catalog: &super::model::CanonicalMembershipCatalog,
    allow_collection_only_obligation: bool,
) -> bool {
    let disallowed = |obligations: &[String]| {
        obligations.iter().any(|obligation| {
            !allow_collection_only_obligation || !collection_obligation_is_allowed(obligation)
        })
    };
    disallowed(&catalog.open_obligations)
        || catalog.membership_view.rows.iter().any(|row| {
            row.occurrences
                .iter()
                .any(|item| disallowed(&item.open_obligations))
        })
}
