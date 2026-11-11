use std::collections::{BTreeMap, BTreeSet};

use super::super::requirement_binding::RequirementBinding;
use super::super::source_action_binding::{SourceActionBindingReport, SourceActionRouteCandidate};
use super::StructuredLeafCandidate;
use super::validation::{candidate, route_identity, route_order, verify_route_facts};

#[derive(Default)]
pub(super) struct JoinedCandidates {
    pub(super) candidates: Vec<StructuredLeafCandidate>,
    pub(super) referenced: BTreeSet<String>,
    pub(super) zero_reference_routes: Vec<SourceActionRouteCandidate>,
    candidate_ids: BTreeSet<String>,
}

impl JoinedCandidates {
    pub(super) fn collect(
        actions: &SourceActionBindingReport,
        source_files: &BTreeMap<String, String>,
        bindings: &BTreeMap<String, &RequirementBinding>,
    ) -> Result<Self, String> {
        let mut joined = Self::default();
        let mut route_ids = BTreeSet::new();
        for route in &actions.candidates {
            verify_route_facts(route, source_files)?;
            if !route_ids.insert(route_identity(route)?) {
                return Err("duplicate source action route candidate".into());
            }
            if route.requirement_binding_ids.is_empty() {
                joined.zero_reference_routes.push(route.clone());
                continue;
            }
            joined.join_route(route, bindings)?;
        }
        joined.sort();
        Ok(joined)
    }

    fn join_route(
        &mut self,
        route: &SourceActionRouteCandidate,
        bindings: &BTreeMap<String, &RequirementBinding>,
    ) -> Result<(), String> {
        let mut route_references = BTreeSet::new();
        for id in &route.requirement_binding_ids {
            if !route_references.insert(id.as_str()) {
                return Err(format!("duplicate requirement binding reference: {id}"));
            }
            let binding = bindings
                .get(id)
                .ok_or_else(|| format!("unknown requirement binding reference: {id}"))?;
            if !SourceActionBindingReport::route_construction_is_within_binding(route, binding)? {
                return Err(format!(
                    "route construction is outside requirement binding branch span: {id}"
                ));
            }
            self.referenced.insert(id.clone());
            self.add(candidate((*binding).clone(), route.clone())?)?;
        }
        Ok(())
    }

    fn add(&mut self, candidate: StructuredLeafCandidate) -> Result<(), String> {
        if !self
            .candidate_ids
            .insert(candidate.identity_fingerprint.clone())
        {
            return Err(format!(
                "duplicate structured leaf candidate identity: {}",
                candidate.identity_fingerprint
            ));
        }
        self.candidates.push(candidate);
        Ok(())
    }

    fn sort(&mut self) {
        self.candidates.sort_by(|left, right| {
            left.identity_fingerprint
                .cmp(&right.identity_fingerprint)
                .then_with(|| {
                    left.requirement_binding
                        .requirement_id
                        .cmp(&right.requirement_binding.requirement_id)
                })
        });
        self.zero_reference_routes.sort_by(route_order);
    }
}
