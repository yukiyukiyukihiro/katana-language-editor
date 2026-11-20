#![cfg(test)]

use super::super::fixture::Case;
use crate::source_closure::{
    generator, generic_interaction_mapping::reviewed_catalog::ReviewedMappingCatalog,
    materializer::SourceClosureMaterializer, operational_loader::SourceClosureInputLoaderVerifier,
};
mod capture;
mod evidence;

pub(super) fn inspect(case: &Case<'_>) -> Result<ReviewedMappingCatalog, String> {
    let fixture = generator::operational_fixture("branch-cut1-reviewed-partition")
        .map_err(|error| error.to_string())?;
    let result = (|| {
        capture::complete(
            &fixture.input_json,
            &fixture.katana_root,
            &case.fixture.source,
        )?;
        let verified = SourceClosureInputLoaderVerifier::load(&fixture.input_json)?;
        assert_eq!(
            verified.input().root.katana_revision,
            case.fixture.source.root.katana_revision
        );
        SourceClosureMaterializer::inspect_reviewed_catalog(&verified, &fixture.katana_root)
    })();
    let cleanup = std::fs::remove_dir_all(&fixture.root).map_err(|error| error.to_string());
    let catalog = result?;
    cleanup?;
    Ok(catalog)
}

pub(super) fn require_same_candidates(
    case: &Case<'_>,
    catalog: &serde_json::Value,
) -> Result<(), String> {
    let rows = catalog["source_table"]
        .as_array()
        .ok_or("reviewed source table missing")?;
    let actual = rows
        .iter()
        .map(|row| {
            row["source_candidate_fingerprint"]
                .as_str()
                .ok_or("reviewed candidate identity missing")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut expected = case
        .fixture
        .binding
        .structured
        .candidates
        .iter()
        .map(|candidate| candidate.identity_fingerprint.as_str())
        .collect::<Vec<_>>();
    expected.sort_unstable();
    assert_eq!(actual, expected);
    assert_eq!(catalog["diagnostic_only"], true);
    assert_eq!(catalog["passing_claimed"], false);
    Ok(())
}
