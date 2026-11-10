use crate::{host::FunctionalEditorHost, projection::LeaseFactory};
use katana_ui_core::{
    egui::text_command_surface::{EguiTextCommandSurfaceRootFactory, SourceAddressProjectionLease},
    molecule::structured::source_address_strip::{SourceAddressPresentation, SourceAddressStrip},
};

#[test]
fn publicly_reexported_source_address_lease_can_join_the_retained_root() -> Result<(), String> {
    let host = FunctionalEditorHost::with_document("document", false)
        .map_err(|error| error.to_string())?;
    let strip = SourceAddressStrip::new(SourceAddressPresentation::new(
        "Untitled",
        "Untitled document",
        "Current document: Untitled",
    ));
    let lease = LeaseFactory::new(&host)
        .issue(1)
        .map_err(|error| error.to_string())?
        .with_source_address(SourceAddressProjectionLease::new(strip));
    let root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(|error| error.to_string())?;
    drop(root);
    Ok(())
}
