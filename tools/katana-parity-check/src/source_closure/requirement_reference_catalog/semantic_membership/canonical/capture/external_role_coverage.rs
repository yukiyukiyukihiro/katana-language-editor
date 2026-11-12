use std::collections::BTreeSet;

use super::super::super::{
    external_facts, identity,
    projection::{MemberView, MembershipState, Target},
    typed_facts::{FactEvidence, TypedFacts, TypedIdentity},
};
use crate::source_closure::requirement_reference_catalog::{
    model::Catalog, semantic_membership::model::Role,
};

pub(super) fn definition_obligation<'a>(
    evidence: &'a FactEvidence<TypedIdentity>,
    view: &MemberView,
) -> Result<Option<&'a str>, String> {
    let facts = match evidence {
        FactEvidence::Captured { facts } => facts,
        FactEvidence::NotCaptured { reason } => return Ok(Some(reason)),
    };
    let complete = has_reviewed_coverage(facts, view, Role::ExternalDefinition)?;
    Ok((!complete).then_some("external_definition_membership_unreviewed"))
}

pub(super) fn invocation_obligation<'a>(
    references: &Catalog,
    evidence: &'a TypedFacts,
    view: &MemberView,
) -> Result<Option<&'a str>, String> {
    let invocations = match &evidence.external_invocation {
        FactEvidence::Captured { facts } => facts,
        FactEvidence::NotCaptured { reason } => return Ok(Some(reason)),
    };
    let complete =
        if let FactEvidence::Captured { facts: definitions } = &evidence.external_definition {
            external_facts::scopes_match(references, definitions, invocations)?
                && has_reviewed_coverage(invocations, view, Role::ExternalInvocation)?
        } else {
            false
        };
    Ok((!complete).then_some("external_invocation_coverage_incomplete"))
}

fn has_reviewed_coverage(
    facts: &[TypedIdentity],
    view: &MemberView,
    role: Role,
) -> Result<bool, String> {
    let captured = facts
        .iter()
        .map(|fact| identity::digest("kle.stage-b.typed-full-identity.v1", fact))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(exactly_reviewed(&captured, reviewed_digests(view, role)))
}

fn reviewed_digests(view: &MemberView, expected_role: Role) -> impl Iterator<Item = &str> {
    view.rows
        .iter()
        .flat_map(|row| &row.occurrences)
        .filter(|occurrence| {
            matches!(
                occurrence.membership_state,
                MembershipState::RoleContractBound
            )
        })
        .flat_map(|occurrence| &occurrence.targets)
        .filter_map(move |target| match target {
            Target::Typed {
                role,
                identity_sha256,
                ..
            } if *role == expected_role => Some(identity_sha256.as_str()),
            _ => None,
        })
}

fn exactly_reviewed<'a>(captured: &[String], reviewed: impl Iterator<Item = &'a str>) -> bool {
    let mut unmatched = captured.iter().map(String::as_str).collect::<BTreeSet<_>>();
    if captured.is_empty() || unmatched.len() != captured.len() {
        return false;
    }
    for digest in reviewed {
        if !unmatched.remove(digest) {
            return false;
        }
    }
    unmatched.is_empty()
}

#[cfg(test)]
mod tests {
    use super::exactly_reviewed;

    #[test]
    fn completeness_requires_exact_nonempty_coverage_without_duplicate_facts() {
        let captures = ["first".into(), "second".into()];
        assert!(exactly_reviewed(&captures, ["second", "first"].into_iter()));
        assert!(!exactly_reviewed(&captures, ["first"].into_iter()));
        assert!(!exactly_reviewed(
            &captures,
            ["first", "second", "first"].into_iter()
        ));
        assert!(!exactly_reviewed(
            &captures,
            ["first", "unrelated"].into_iter()
        ));
        assert!(!exactly_reviewed(
            &["first".into(), "first".into()],
            ["first"].into_iter()
        ));
        assert!(!exactly_reviewed(&[], [].into_iter()));
    }
}
