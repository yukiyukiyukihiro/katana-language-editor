use super::{InvalidEvidence, SourceParents, family, hash};
use crate::source_closure::{
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    requirement_reference_catalog::semantic_membership::canonical as semantic,
    static_command::ValidatedFamilyCd,
};
use std::sync::Arc;

mod dispatch;
mod handlers;
mod inspection;
pub(in crate::source_closure) use inspection::BranchInspection;
mod parsed;
mod source;
mod test_support;
#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum Qualification {
    #[serde(rename = "unresolved_no_reviewed_relation")]
    Open,
    ExecutionRequired {
        proof: String,
        outcome: String,
    },
    TestSourceSupportOpen {
        proof: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
struct Relation {
    ordinal: usize,
    raw_identity: String,
    branch_id: String,
    branch_identity: String,
    edge_identity: String,
    owner: String,
    kind: String,
    span: String,
    occurrence_identity: Option<String>,
    qualification: Qualification,
}

pub(super) struct BranchRelations {
    parents: String,
    inputs: Vec<source::BranchInput>,
    checked: Arc<ValidatedFamilyCd>,
    projection: source::PreparedProjection,
    dispatch: dispatch::DispatchScope,
    command_sites: dispatch::CommandSites,
    handlers: handlers::HandlerScope,
    bound_handlers: dispatch::CommandSites,
    rows: Vec<Relation>,
}

pub(super) fn derive(
    p: &SourceParents<'_>,
    checked: &family::ValidatedFamily,
    view: &semantic::ReferenceCatalogView,
) -> Result<BranchRelations, InvalidEvidence> {
    let source::Scope {
        inputs,
        dispatch,
        handlers,
    } = source::capture(p, &checked.checked)?;
    let occurrence = hash(&family::key::subject(view)?)?;
    let command_sites = dispatch.project(&checked.checked, &occurrence)?;
    let projection = source::PreparedProjection::new(&checked.checked, p, &inputs)?;
    let mut rows = projection.project(&inputs, &checked.checked, &occurrence)?;
    let bound_handlers = handlers.project(&checked.checked, p.t2, &occurrence, &mut rows)?;
    Ok(BranchRelations {
        parents: hash(&(p.inventory, p.t2, p.t3, p.structured, p.scopes, p.semantic))?,
        inputs,
        checked: Arc::clone(&checked.checked),
        projection,
        dispatch,
        command_sites,
        handlers,
        bound_handlers,
        rows,
    })
}

fn occurrence(evidence: &semantic::CanonicalMembershipEvidence) -> Result<String, InvalidEvidence> {
    let view = semantic::reference_catalog_view(evidence)?;
    hash(&family::key::subject(&view)?)
}

impl BranchRelations {
    pub(super) fn require(&self, binding: &CanonicalLeafBindingEvidence) -> Result<(), String> {
        self.validate(binding, &self.rows)
    }

    fn validate(
        &self,
        binding: &CanonicalLeafBindingEvidence,
        claims: &[Relation],
    ) -> Result<(), String> {
        let parent = hash(&(
            &binding.inventory,
            &binding.t2,
            &binding.t3,
            &binding.structured,
            &binding.branch_scopes,
            &binding.semantic_memberships,
        ))
        .map_err(|error| error.to_string())?;
        if parent != self.parents {
            return Err("branch relation parents differ from final binding".into());
        }
        source::require_raw(&self.inputs, &binding.t2.unbound_branches)?;
        let subject =
            occurrence(&binding.semantic_memberships).map_err(|error| error.to_string())?;
        self.dispatch
            .require(&self.checked, &subject, &self.command_sites)?;
        let mut expected = self
            .projection
            .project(&self.inputs, &self.checked, &subject)
            .map_err(|error| error.to_string())?;
        let bound = self
            .handlers
            .project(&self.checked, &binding.t2, &subject, &mut expected)?;
        if bound != self.bound_handlers {
            return Err("bound handler claims differ from verified occurrence".into());
        }
        Self::require_claims(claims, &expected)
    }

    fn require_claims(claims: &[Relation], expected: &[Relation]) -> Result<(), String> {
        if claims.len() != expected.len() {
            return Err("branch relation population differs from raw unbound".into());
        }
        for (actual, expected) in claims.iter().zip(expected) {
            if actual.ordinal != expected.ordinal || actual.branch_id != expected.branch_id {
                return Err(
                    "branch relation identity/order differs from checked typed source".into(),
                );
            }
            if actual.qualification != expected.qualification {
                return Err("branch relation role differs from checked typed source".into());
            }
            if actual != expected {
                return Err(
                    "branch relation identity/order differs from checked typed source".into(),
                );
            }
        }
        Ok(())
    }
}
