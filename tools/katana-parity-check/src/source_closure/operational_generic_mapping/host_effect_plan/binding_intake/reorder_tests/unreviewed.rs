use super::*;

#[test]
fn rejects_unreviewed_transfer_construction_even_with_matching_branch_and_media()
-> Result<(), String> {
    let evidence = bytes(&binding(&transfer(), TRANSFER_CASE))?;
    for (path, digest, span) in [
        (DRAG_SOURCE, DRAG_SHA256, UNGROUP_CONSTRUCTION),
        ("different.rs", DRAG_SHA256, TRANSFER_CONSTRUCTION),
        (DRAG_SOURCE, CATALOG_EXCERPT, TRANSFER_CONSTRUCTION),
    ] {
        let mut stage = transfer();
        stage.source_action_route.construction.path = path.into();
        stage.source_action_route.construction.sha256 = digest.into();
        stage.source_action_route.construction.span = span.into();
        assert!(classify(&stage).is_none());
        assert!(validate(&stage, &evidence).is_err());
    }
    Ok(())
}
