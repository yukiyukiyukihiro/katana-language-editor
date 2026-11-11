use std::collections::BTreeSet;

use super::super::super::{
    identity,
    projection::{MemberView, MembershipState, Target},
    typed_facts::{FactEvidence, TypedIdentity},
};
use crate::source_closure::requirement_reference_catalog::semantic_membership::model::Role;

pub(super) fn obligation<'a>(
    evidence: &'a FactEvidence<TypedIdentity>,
    view: &MemberView,
) -> Result<Option<&'a str>, String> {
    let facts = match evidence {
        FactEvidence::Captured { facts } => facts,
        FactEvidence::NotCaptured { reason } => return Ok(Some(reason)),
    };
    let captured = facts
        .iter()
        .map(|fact| identity::digest("kle.stage-b.typed-full-identity.v1", fact))
        .collect::<Result<Vec<_>, _>>()?;
    let complete = exactly_reviewed(&captured, reviewed_digests(view));
    Ok((!complete).then_some("external_definition_membership_unreviewed"))
}

fn reviewed_digests(view: &MemberView) -> impl Iterator<Item = &str> {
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
        .filter_map(|target| match target {
            Target::Typed {
                role: Role::ExternalDefinition,
                identity_sha256,
                ..
            } => Some(identity_sha256.as_str()),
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
