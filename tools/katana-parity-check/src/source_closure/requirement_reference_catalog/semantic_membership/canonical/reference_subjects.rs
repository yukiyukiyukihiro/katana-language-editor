use super::{CanonicalMembershipEvidence, identity};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct ReferenceSubject {
    pub(in crate::source_closure) row_id: String,
    pub(in crate::source_closure) occurrence_id: String,
    pub(in crate::source_closure) ordered_candidates_sha256: String,
    pub(in crate::source_closure) path: String,
    pub(in crate::source_closure) file_sha256: String,
}

pub(in crate::source_closure) struct ReferenceCatalogView {
    pub(in crate::source_closure) identity: String,
    pub(in crate::source_closure) subjects: Vec<(String, String, ReferenceSubject)>,
}

pub(in crate::source_closure) fn reference_catalog_view(
    evidence: &CanonicalMembershipEvidence,
) -> Result<ReferenceCatalogView, String> {
    let CanonicalMembershipEvidence::Captured { catalog } = evidence else {
        return Err("reference closure requires captured semantic reference catalog".into());
    };
    let mut subjects = Vec::new();
    for row in &catalog.references.rows {
        let id = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
        collect_subjects(row, &id, &mut subjects)?;
    }
    Ok(ReferenceCatalogView {
        identity: identity::hash(&catalog.references)?,
        subjects,
    })
}

fn collect_subjects(
    row: &crate::source_closure::requirement_reference_catalog::model::RequirementRow,
    row_id: &str,
    subjects: &mut Vec<(String, String, ReferenceSubject)>,
) -> Result<(), String> {
    for occurrence in &row.occurrences {
        let occurrence_id =
            identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?;
        let candidates =
            identity::digest("kle.stage-b.ordered-candidates.v1", &occurrence.candidates)?;
        for file in occurrence.authenticated_files() {
            subjects.push((
                row.requirement_id.clone(),
                occurrence.content.clone(),
                ReferenceSubject {
                    row_id: row_id.into(),
                    occurrence_id: occurrence_id.clone(),
                    ordered_candidates_sha256: candidates.clone(),
                    path: file.path.clone(),
                    file_sha256: file.sha256.clone(),
                },
            ));
        }
    }
    Ok(())
}
