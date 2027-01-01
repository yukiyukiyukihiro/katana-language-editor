use std::collections::BTreeMap;

use serde::Serialize;

use crate::source_closure::{
    artifact_model::BranchRecord, structured_leaf_candidates::StructuredLeafCandidate,
};

#[derive(Serialize)]
pub(super) struct CandidateNesting {
    enclosing_candidate: String,
    contained_candidates: Vec<String>,
}

#[derive(Clone, Copy)]
struct SourceScope<'a> {
    candidate: &'a str,
    start: usize,
    end: usize,
}

impl SourceScope<'_> {
    fn encloses(self, other: Self) -> bool {
        self.start <= other.start
            && other.end <= self.end
            && (self.start, self.end) != (other.start, other.end)
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct RouteScopeKey<'a> {
    requirement: &'a str,
    path: &'a str,
    source_digest: &'a str,
    profiles: &'a [String],
    route: Vec<u8>,
}

impl<'a> RouteScopeKey<'a> {
    fn from_candidate(
        candidate: &'a StructuredLeafCandidate,
        profiles: &'a [String],
    ) -> Result<Self, String> {
        let binding = &candidate.requirement_binding;
        Ok(Self {
            requirement: &binding.requirement_id,
            path: &binding.source_path,
            source_digest: &binding.source_sha256,
            profiles,
            route: serde_json::to_vec(&candidate.route).map_err(|error| error.to_string())?,
        })
    }
}

pub(super) fn collect(
    candidates: &[StructuredLeafCandidate],
    branches: &[BranchRecord],
) -> Result<Vec<CandidateNesting>, String> {
    let profile_by_branch = branches
        .iter()
        .map(|branch| {
            (
                branch.branch_id.as_str(),
                branch.active_profile_ids.as_slice(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut groups = BTreeMap::<RouteScopeKey<'_>, Vec<SourceScope<'_>>>::new();
    for candidate in candidates {
        let binding = &candidate.requirement_binding;
        let profiles = profile_by_branch
            .get(binding.branch_id.as_str())
            .ok_or("source candidate nesting requires a verified branch profile")?;
        let key = RouteScopeKey::from_candidate(candidate, profiles)?;
        groups.entry(key).or_default().push(SourceScope {
            candidate: &candidate.identity_fingerprint,
            start: binding.span_start_line,
            end: binding.span_end_line,
        });
    }
    Ok(nesting_for_groups(groups.into_values()))
}

fn nesting_for_groups<'a>(
    groups: impl IntoIterator<Item = Vec<SourceScope<'a>>>,
) -> Vec<CandidateNesting> {
    let mut links = Vec::new();
    for scopes in groups {
        for scope in &scopes {
            let mut contained_candidates = scopes
                .iter()
                .filter(|other| scope.encloses(**other))
                .map(|other| other.candidate.to_owned())
                .collect::<Vec<_>>();
            if !contained_candidates.is_empty() {
                contained_candidates.sort();
                links.push(CandidateNesting {
                    enclosing_candidate: scope.candidate.to_owned(),
                    contained_candidates,
                });
            }
        }
    }
    links.sort_by(|left, right| left.enclosing_candidate.cmp(&right.enclosing_candidate));
    links
}

#[cfg(test)]
mod tests {
    use super::{SourceScope, nesting_for_groups};

    #[test]
    fn links_only_strictly_contained_scopes_within_the_same_group() {
        let scope = |candidate, start, end| SourceScope {
            candidate,
            start,
            end,
        };
        let links = nesting_for_groups([
            vec![
                scope("outer", 1, 8),
                scope("inner", 2, 5),
                scope("crosses", 4, 9),
            ],
            vec![scope("other-route", 3, 4)],
            vec![scope("equal-a", 1, 2), scope("equal-b", 1, 2)],
        ]);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].enclosing_candidate, "outer");
        assert_eq!(links[0].contained_candidates, ["inner"]);
    }
}
