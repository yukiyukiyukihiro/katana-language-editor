use super::fixture_catalog;
use crate::source_closure::{
    fingerprint::sha256_hex,
    source_anchor::{
        generation::scan_aliases, model::SourceAnchorCatalog, scan::scan_file,
        validation::CatalogValidator,
    },
    source_requirement_alias_ledger::RequirementSourceAliasLedger,
};

#[test]
fn consistency_reconstruction_rejects_same_named_valid_other_trait_node() -> Result<(), String> {
    let (mut source, _, mut catalog) = fixture_catalog()?;
    let body = "struct Target; trait Left {} trait Right {}\nimpl Left for Target { fn same() {} }\nimpl Right for Target { fn same() {} }\n";
    replace_fixture_source(&mut source, &mut catalog, body)?;
    assert_other_trait_node_is_rejected(&mut source, &mut catalog)
}

fn replace_fixture_source(
    source: &mut crate::source_closure::artifact_model::SourceClosureArtifact,
    catalog: &mut SourceAnchorCatalog,
    body: &str,
) -> Result<(), String> {
    let syntax = syn::parse_file(body).map_err(|error| error.to_string())?;
    let file = catalog.files.first_mut().ok_or("fixture has no files")?;
    let aliases = RequirementSourceAliasLedger::verified_alias_entries()?
        .into_iter()
        .filter(|alias| alias.source_path == file.path)
        .collect::<Vec<_>>();
    file.source_utf8 = body.into();
    file.sha256 = sha256_hex(body.as_bytes());
    file.anchors = scan_aliases(body, &syntax, &aliases)?;
    file.unresolved_syntax = scan_file(body, &syntax)?.1;
    let source_file = source
        .files
        .iter_mut()
        .find(|entry| entry.path == file.path)
        .ok_or("fixture closure has no matching file")?;
    source_file.sha256 = file.sha256.clone();
    let bytes = source.publication_bytes()?;
    catalog.source_closure_sha256 = sha256_hex(&bytes);
    CatalogValidator::validate_embedded_catalog(catalog, source, &bytes)?;
    Ok(())
}

fn assert_other_trait_node_is_rejected(
    source: &mut crate::source_closure::artifact_model::SourceClosureArtifact,
    catalog: &mut SourceAnchorCatalog,
) -> Result<(), String> {
    let file = catalog.files.first_mut().ok_or("fixture has no files")?;
    let index = file
        .anchors
        .iter()
        .position(|anchor| anchor.owner == "impl <Target as Left>" && anchor.name == "same")
        .ok_or("fixture has no left impl method")?;
    let target = &file.anchors[index];
    let replacement = file
        .anchors
        .iter()
        .find(|anchor| {
            anchor.owner == "impl <Target as Right>"
                && anchor.name == target.name
                && anchor.requirement_id == target.requirement_id
                && anchor.short_reference == target.short_reference
        })
        .ok_or("fixture has no matching right impl method")?
        .clone();
    assert_eq!(replacement.node_sha256, target.node_sha256);
    file.anchors[index] = replacement;
    file.anchors.sort();
    let bytes = source.publication_bytes()?;
    let error = CatalogValidator::validate_embedded_catalog(catalog, source, &bytes)
        .err()
        .ok_or("another valid same-name trait node replaced the original candidate")?;
    assert!(error.contains("consistency reconstruction"), "{error}");
    Ok(())
}
