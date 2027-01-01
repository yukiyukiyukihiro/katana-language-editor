use super::{
    InvalidEvidence, SourceParents, family, hash,
    model::{
        ContributingSubject, OpenReferenceReason, ReferenceResolution, SourceDisposition,
        SubjectRelation,
    },
    routes,
};
use crate::source_closure::{
    requirement_binding::{
        RequirementBindingUnresolved,
        reference_roles::{
            PinnedRoleEvidence, ReferenceKey, ReferenceRole, ReviewedReferenceBinding,
            ReviewedReferenceBindings,
        },
    },
    requirement_reference_catalog::semantic_membership::canonical::ReferenceCatalogView,
};
use std::collections::BTreeMap;

type KnownReferences<'a> = BTreeMap<&'a ReferenceKey, &'a ReviewedReferenceBinding>;

pub(super) fn solve(
    parents: &SourceParents<'_>,
    roles: &ReviewedReferenceBindings,
    view: &ReferenceCatalogView,
    commands: &family::ValidatedFamily,
) -> Result<Vec<ReferenceResolution>, InvalidEvidence> {
    let known = roles
        .entries
        .iter()
        .map(|row| (&row.key, row))
        .collect::<KnownReferences<'_>>();
    let mut records = parents
        .t2
        .unresolved
        .iter()
        .map(|raw| resolution(parents, raw, &known, view, commands))
        .collect::<Result<Vec<_>, _>>()?;
    records.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(records)
}

fn resolution(
    parents: &SourceParents<'_>,
    raw: &RequirementBindingUnresolved,
    known: &KnownReferences<'_>,
    view: &ReferenceCatalogView,
    commands: &family::ValidatedFamily,
) -> Result<ReferenceResolution, InvalidEvidence> {
    let key = ReferenceKey {
        requirement_id: raw.requirement_id.clone(),
        short_reference: raw.short_reference.clone(),
        source_path: raw.source_path.clone(),
    };
    let mut record = ReferenceResolution {
        key: key.clone(),
        raw_reason: raw.reason.clone(),
        subjects: Vec::new(),
        edges: Vec::new(),
        disposition: open(OpenReferenceReason::UnreviewedReference),
    };
    if let Some(row) = known.get(&key) {
        record.edges = row.edges.clone();
        record.disposition = disposition(parents, &record, view, commands)?;
        record.subjects = subjects(view, &record)?;
    }
    Ok(record)
}

fn subjects(
    view: &ReferenceCatalogView,
    record: &ReferenceResolution,
) -> Result<Vec<ContributingSubject>, InvalidEvidence> {
    let key = &record.key;
    let subjects = view
        .subjects
        .iter()
        .filter(|(id, _, subject)| *id == key.requirement_id && subject.path == key.source_path)
        .map(|(_, selector, subject)| ContributingSubject {
            identity: subject.clone(),
            relation: subject_relation(record, selector, subject),
        })
        .collect::<Vec<_>>();
    if subjects.is_empty() {
        return Err(InvalidEvidence::Pin(format!(
            "reference occurrence missing: {}",
            key.source_path
        )));
    }
    Ok(subjects)
}

fn subject_relation(
    record: &ReferenceResolution,
    selector: &str,
    subject: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ReferenceSubject,
) -> SubjectRelation {
    if let SourceDisposition::StaticCommandFamilyVerified { subject: exact, .. } =
        &record.disposition
        && family::key::same_subject(subject, exact)
    {
        return SubjectRelation::ExactStaticCommandOrigin;
    }
    /* WHY: 同じファイルの別シンボル参照を経路や semantic の証明に転用しない。 */
    if matches!(record.disposition, SourceDisposition::RoutesVerified { .. })
        && selector == record.key.short_reference
        && record.edges.iter().any(|edge| {
            matches!(edge.role, ReferenceRole::RouteCandidate { .. })
                && edge.evidence_path == subject.path
                && edge.file_sha == subject.file_sha256
        })
    {
        SubjectRelation::ExactRouteOrigin
    } else {
        SubjectRelation::FileProvenanceContext
    }
}

fn primary(record: &ReferenceResolution) -> Result<&PinnedRoleEvidence, InvalidEvidence> {
    let primary = record
        .edges
        .iter()
        .filter(|edge| edge.role != ReferenceRole::SharedHostTransport)
        .collect::<Vec<_>>();
    match primary.as_slice() {
        [edge] => Ok(*edge),
        _ => Err(InvalidEvidence::Pin(
            "reference requires one primary edge".into(),
        )),
    }
}

fn disposition(
    parents: &SourceParents<'_>,
    record: &ReferenceResolution,
    view: &ReferenceCatalogView,
    commands: &family::ValidatedFamily,
) -> Result<SourceDisposition, InvalidEvidence> {
    let edge = primary(record)?;
    match &edge.role {
        ReferenceRole::DeclarationTestSupport => Ok(SourceDisposition::ProvenanceVerified {
            primary_edge_sha256: hash(edge)?,
        }),
        ReferenceRole::RouteCandidate { candidate_links } if candidate_links.is_empty() => {
            Ok(open(OpenReferenceReason::NoProvenStructuredRoute))
        }
        ReferenceRole::RouteCandidate { candidate_links } => {
            Ok(SourceDisposition::RoutesVerified {
                routes: routes::derive(parents, candidate_links)?,
            })
        }
        ReferenceRole::StaticCommandFamilyOrigin => {
            family::resolve(&record.key, edge, view, commands)
        }
        ReferenceRole::SharedHostTransport => Err(InvalidEvidence::Pin(
            "shared transport cannot resolve a reference".into(),
        )),
    }
}

fn open(reason: OpenReferenceReason) -> SourceDisposition {
    SourceDisposition::Open { reason }
}
