#![cfg(test)]

use super::{WorkspaceAppOwner, WorkspaceLeaseProvider, tests::fixture::Fixture};
use crate::search_navigation::rendered_root_tests::support::{render::render, transport::Dispatch};
use crate::{FunctionalEditorHost, SelectionIntent, WorkspaceViewMode};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::{
    egui::text_command_surface::{
        EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory,
    },
    text_surface::{TextSurfaceScrollAlignment, TextSurfaceScrollTarget},
};
use std::{cell::RefCell, error::Error, path::Path, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const DOCUMENT_ROWS: usize = 160;
const JUMP_ROW: usize = 110;

#[test]
fn markdown_jump_reaches_the_live_kuc_root_without_editing_the_document() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let path = fixture.directory.path().join("jump.md");
    let text = "line with 日本語 and ⭐️\n".repeat(DOCUMENT_ROWS);
    std::fs::write(&path, &text)?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let (mut provider, mut root) = retain(&owner)?;
    let context = egui::Context::default();
    Dispatch.forward(render(&context, &mut root, Vec::new())?.0)?;

    jump(&owner, &path)?;
    let host = active_host(&owner)?;
    let before = host.state();
    assert_eq!(owner.borrow().view().view_mode, WorkspaceViewMode::CodeOnly);
    let request = project_jump(&mut provider, &mut root, &host)?;
    Dispatch.forward(render(&context, &mut root, Vec::new())?.0)?;
    let ack = host.terminal_scroll_ack(&request.token)?;
    assert!(ack.scroll_y > 0);
    assert!(ack.target_bounds.is_some());
    assert_eq!(host.state(), before);
    assert_eq!(std::fs::read_to_string(&path)?, text);
    assert!(host.shared().borrow().search_navigation.pending().is_none());
    Ok(())
}

#[test]
fn markdown_jump_does_not_cross_an_intervening_tab_binding() -> TestResult {
    let fixture = Fixture::new(Some(0))?;
    let a = fixture.directory.path().join("a.md");
    let b = fixture.directory.path().join("b.md");
    let owner = Rc::new(RefCell::new(fixture.owner));
    let (mut provider, mut root) = retain(&owner)?;
    jump(&owner, &a)?;
    for path in [&b, &a] {
        owner
            .borrow_mut()
            .select_document(path, SelectionIntent::Foreground)?
            .binding_epoch?;
        let lease = provider.synchronize_lease().map_err(debug)?;
        root.synchronize_with_lease(lease).map_err(debug)?;
        let host = active_host(&owner)?;
        assert!(host.shared().borrow().search_navigation.pending().is_none());
    }
    Ok(())
}

fn project_jump(
    provider: &mut WorkspaceLeaseProvider,
    root: &mut EguiTextCommandSurfaceHostRoot,
    host: &FunctionalEditorHost,
) -> TestResult<katana_ui_core::text_surface::TextSurfaceScrollRequest> {
    let lease = provider.synchronize_lease().map_err(debug)?;
    root.synchronize_with_lease(lease).map_err(debug)?;
    let pending = || host.shared().borrow().search_navigation.pending();
    let request = pending().ok_or("missing KUC logical-row request")?;
    assert_eq!(
        request.target,
        TextSurfaceScrollTarget::LogicalRow {
            logical_row: JUMP_ROW
        }
    );
    assert_eq!(request.alignment, TextSurfaceScrollAlignment::Center);
    let lease = provider.synchronize_lease().map_err(debug)?;
    root.synchronize_with_lease(lease).map_err(debug)?;
    assert_eq!(pending(), Some(request.clone()));
    Ok(request)
}

fn retain(
    owner: &Rc<RefCell<WorkspaceAppOwner>>,
) -> TestResult<(WorkspaceLeaseProvider, EguiTextCommandSurfaceHostRoot)> {
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(owner));
    let lease = provider.retain_lease().map_err(debug)?;
    let root = EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(lease)
        .map_err(debug)?;
    Ok((provider, root))
}

fn jump(owner: &Rc<RefCell<WorkspaceAppOwner>>, path: &Path) -> TestResult {
    owner
        .borrow_mut()
        .select_document_and_jump(path, JUMP_ROW)?
        .binding_epoch?;
    Ok(())
}

fn active_host(owner: &Rc<RefCell<WorkspaceAppOwner>>) -> TestResult<FunctionalEditorHost> {
    owner
        .borrow()
        .coordinator
        .active_host()
        .cloned()
        .ok_or_else(|| "no active host".into())
}

fn debug(error: impl std::fmt::Debug) -> Box<dyn Error> {
    format!("{error:?}").into()
}
