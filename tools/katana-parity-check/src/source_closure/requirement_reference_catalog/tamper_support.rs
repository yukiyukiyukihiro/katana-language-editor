use super::*;

type ForgedAnchorInputs = (
    serde_json::Value,
    crate::source_closure::artifact_model::SourceClosureArtifact,
    Vec<u8>,
    String,
    String,
);

pub(super) fn rewrite_anchor_source(fixture: &Fixture) -> Result<ForgedAnchorInputs, String> {
    let mut closure = fixture.closure.clone();
    let mut value = serde_json::to_value(&fixture.anchors).map_err(|error| error.to_string())?;
    let file = value["files"][0]
        .as_object_mut()
        .ok_or("missing anchor file")?;
    let path = file["path"].as_str().ok_or("missing path")?.to_string();
    let text = format!(
        "{}\n// forged source\n",
        file["source_utf8"].as_str().ok_or("missing source")?
    );
    let hash = sha256_hex(text.as_bytes());
    file.insert("source_utf8".into(), text.into());
    file.insert("sha256".into(), hash.clone().into());
    closure
        .files
        .iter_mut()
        .find(|file| file.path == path)
        .ok_or("missing closure file")?
        .sha256 = hash.clone();
    let closure_bytes = closure.publication_bytes()?;
    Ok((value, closure, closure_bytes, path, hash))
}

pub(super) fn rebuild_anchor_catalog(
    mut value: serde_json::Value,
    closure: &crate::source_closure::artifact_model::SourceClosureArtifact,
    closure_bytes: &[u8],
) -> Result<(SourceAnchorCatalog, Vec<u8>), String> {
    value["source_closure_sha256"] = sha256_hex(closure_bytes).into();
    let anchors: SourceAnchorCatalog =
        serde_json::from_value(value).map_err(|error| error.to_string())?;
    crate::source_closure::source_anchor::validation::CatalogValidator::validate_embedded_catalog(
        &anchors,
        closure,
        closure_bytes,
    )?;
    let anchor_bytes = generation::canonical(&anchors)?;
    Ok((anchors, anchor_bytes))
}

pub(super) fn refresh_catalog_file_hashes(catalog: &mut Catalog, path: &str, hash: &str) {
    for item in catalog.rows.iter_mut().flat_map(|row| &mut row.occurrences) {
        if let Some(file) = &mut item.file
            && file.path == path
        {
            file.sha256 = hash.into();
        }
        for candidate in &mut item.candidates {
            if candidate.path == path {
                candidate.file_sha256 = hash.into();
            }
        }
    }
}

pub(super) fn assert_forged_catalog_rejected(
    fixture: &Fixture,
    closure: &crate::source_closure::artifact_model::SourceClosureArtifact,
    closure_bytes: &[u8],
    anchors: &SourceAnchorCatalog,
    anchor_bytes: &[u8],
    catalog: &Catalog,
) -> Result<(), String> {
    let error = super::super::super::validation::validate_bytes(
        &generation::canonical(catalog)?,
        closure,
        closure_bytes,
        anchor_bytes,
        anchors,
        &fixture.sdk,
    )
    .err()
    .ok_or("self-consistent forged SDK source accepted")?;
    assert!(
        error.contains("SDK-authenticated source differs"),
        "{error}"
    );
    Ok(())
}
