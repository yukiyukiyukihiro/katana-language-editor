use super::{admission_witness::CaptureWitnessEvidence, identity};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, BranchRecord},
    fingerprint::sha256_hex,
    requirement_reference_catalog::{
        line_ranges,
        model::{
            Catalog, FileIdentity, FileLineRangeIdentity, Occurrence, RequirementRow, Span,
            SyntaxEvidence,
        },
    },
};
use serde::{Deserialize, Serialize};

#[path = "reviewed_search_source.rs"]
mod reviewed;

struct RoutePin {
    requirement: &'static str,
    row: &'static str,
    occurrence: &'static str,
    action: &'static str,
    range_sha256: &'static str,
    branches: &'static [BranchPin],
    definition: SnippetPin,
    construction: SnippetPin,
    dispatch: SnippetPin,
}
struct BranchPin {
    kind: &'static str,
    first: usize,
    last: usize,
    lines_sha256: &'static str,
    condition_sha256: &'static str,
}
struct SnippetPin {
    path: &'static str,
    file_sha256: &'static str,
    start: usize,
    end: usize,
    sha256: &'static str,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SearchRouteFact {
    pub(super) requirement_id: String,
    pub(super) row_identity: String,
    pub(super) occurrence_identity: String,
    pub(super) ordinal: usize,
    pub(super) action: String,
    pub(super) range: FileLineRangeIdentity,
    pub(super) branches: Vec<SearchBranch>,
    pub(super) definition: SourceSnippet,
    pub(super) construction: SourceSnippet,
    pub(super) dispatch: SourceSnippet,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SearchBranch {
    branch_id: String,
    kind: String,
    condition_sha256: String,
    lines: FileLineRangeIdentity,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceSnippet {
    file: FileIdentity,
    syntax: SyntaxEvidence,
}

type Sources<'a> = [(&'a str, &'a str, &'a str)];

pub(super) fn capture(
    refs: &Catalog,
    catalog: &BranchCatalogArtifact,
    sources: &Sources<'_>,
    witness: &CaptureWitnessEvidence,
) -> Result<Vec<SearchRouteFact>, String> {
    if !matches!(witness, CaptureWitnessEvidence::Captured { .. }) {
        return Ok(Vec::new());
    }
    let mut routes = Vec::new();
    for pin in reviewed::ROUTES {
        let Some((row, occurrence, range)) = find_range(refs, pin) else {
            continue;
        };
        validate_reference(pin, row, occurrence, range)?;
        if let Some(fact) = capture_route(pin, occurrence, range, catalog, sources)? {
            routes.push(fact);
        }
    }
    Ok(routes)
}

type RangeOccurrence<'a> = (
    &'a RequirementRow,
    &'a Occurrence,
    &'a FileLineRangeIdentity,
);

fn find_range<'a>(refs: &'a Catalog, pin: &RoutePin) -> Option<RangeOccurrence<'a>> {
    let row = refs
        .rows
        .iter()
        .find(|row| row.requirement_id == pin.requirement)?;
    let occurrence = row.occurrences.first()?;
    Some((row, occurrence, occurrence.line_range.as_ref()?))
}

fn validate_reference(
    pin: &RoutePin,
    row: &RequirementRow,
    occurrence: &Occurrence,
    range: &FileLineRangeIdentity,
) -> Result<(), String> {
    if identity::digest("kle.stage-b.row-full-identity.v1", row)? != pin.row
        || identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?
            != pin.occurrence
        || range.excerpt.sha256 != pin.range_sha256
        || range.file.path != pin.construction.path
        || range.file.sha256 != pin.construction.file_sha256
    {
        return Err(format!(
            "reviewed search source reference differs: {}",
            pin.requirement
        ));
    }
    Ok(())
}

fn capture_route(
    pin: &RoutePin,
    occurrence: &Occurrence,
    range: &FileLineRangeIdentity,
    catalog: &BranchCatalogArtifact,
    sources: &Sources<'_>,
) -> Result<Option<SearchRouteFact>, String> {
    let source = find_source(sources, &range.file.path, &range.file.sha256)?;
    let Some(branches) = capture_branches(pin, catalog, range, source)? else {
        return Ok(None);
    };
    let construction = snippet(&pin.construction, sources)?;
    verify_construction(range, &branches, &construction)?;
    Ok(Some(SearchRouteFact {
        requirement_id: pin.requirement.into(),
        row_identity: pin.row.into(),
        occurrence_identity: pin.occurrence.into(),
        ordinal: occurrence.ordinal,
        action: pin.action.into(),
        range: range.clone(),
        branches,
        definition: snippet(&pin.definition, sources)?,
        construction,
        dispatch: snippet(&pin.dispatch, sources)?,
    }))
}

#[path = "search_route_evidence.rs"]
mod evidence;
use evidence::{capture_branches, find_source, snippet, verify_construction};

#[path = "search_route_roles.rs"]
mod roles;
pub(super) use roles::{reviewed_entries, validate_target};

#[path = "search_route_mapping.rs"]
mod mapping;
pub(in crate::source_closure) use mapping::{ReviewedSearchRoute, reviewed_search_links};
