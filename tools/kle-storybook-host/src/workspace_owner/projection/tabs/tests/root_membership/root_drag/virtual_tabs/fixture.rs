use super::TestResult;
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{
    FunctionalEditorHost, TextDocumentRegistry, TextTabGroups, WorkspaceAppOwner,
    WorkspaceNavigationCoordinator,
};
use std::path::Path;

pub(super) fn with_virtual(path: &str) -> TestResult<Fixture> {
    let mut fixture = Fixture::new(Some(0), false)?;
    let registry = registry(&fixture, Path::new(path))?;
    let mut context = fixture.owner.context;
    context.groups = TextTabGroups::new(Vec::new());
    fixture.owner = WorkspaceAppOwner::new(
        WorkspaceNavigationCoordinator::owner_test_registry(registry),
        context,
    );
    Ok(fixture)
}

fn registry(fixture: &Fixture, path: &Path) -> TestResult<TextDocumentRegistry> {
    let layout = Records::capture(fixture.owner.coordinator.registry_for_owner());
    let mut registry = TextDocumentRegistry::new();
    for (index, slot) in layout.slots.into_iter().enumerate() {
        if index == 0 {
            let host = FunctionalEditorHost::with_document("日本語⭐️ virtual document", true)?;
            Records::push(&mut registry, path, false, Payload::Text(host));
        } else {
            Records::push(&mut registry, &slot.path, slot.pinned, slot.payload);
        }
    }
    Records::active(&mut registry, Some(0));
    Ok(registry)
}
