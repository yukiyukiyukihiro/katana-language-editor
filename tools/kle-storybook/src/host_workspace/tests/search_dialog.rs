use super::{Fixture, TestResult};
use crate::host_types::StorybookHost;
use katana_language_editor_egui::KucRootBindingReceipt;
use kle_storybook_host::ActiveDocumentView;

mod filename_filters;
mod history;
mod input;
mod markdown_jump;
mod modal_modes;

#[test]
fn workspace_dialog_uses_real_tree_and_kuc_text_input_without_editing_the_document() -> TestResult {
    let fixture = Fixture::new()?;
    let path = fixture.directory.path().join("日本語⭐️.md");
    std::fs::write(&path, "caller body")?;
    let mut host = fixture.start(Vec::new())?;
    let before = active(&host)?;
    open(&host)?;
    let context = egui::Context::default();
    let first = input::render(&context, &mut host, Vec::new())?;
    let typed = input::render(
        &context,
        &mut host,
        vec![egui::Event::Text("日本語⭐️".into())],
    )?;
    assert_eq!(active(&host)?, before);
    let result = select_first(&context, &mut host)?;
    assert_selected(&host, &path)?;
    assert_stable_receipts([&first, &typed, &result]);
    assert_eq!(std::fs::read_to_string(&path)?, "caller body");
    Ok(())
}

#[test]
fn owner_closed_modal_stays_closed_across_real_root_frames() -> TestResult {
    let fixture = Fixture::new()?;
    let mut host = fixture.start(Vec::new())?;
    let before = active(&host)?;
    let context = egui::Context::default();
    let first = input::render(&context, &mut host, Vec::new())?;
    let second = input::render(&context, &mut host, Vec::new())?;
    assert_stable_receipts([&first, &second]);
    assert_eq!(active(&host)?, before);
    assert!(
        !host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .owner
            .borrow()
            .view()
            .search_modal_open
    );
    Ok(())
}

fn open(host: &StorybookHost) -> TestResult {
    host.workspace
        .as_ref()
        .ok_or("workspace")?
        .owner
        .borrow_mut()
        .set_search_modal_open(true)?
        .binding_epoch?;
    Ok(())
}

fn active(host: &StorybookHost) -> TestResult<ActiveDocumentView> {
    Ok(host
        .workspace
        .as_ref()
        .ok_or("workspace")?
        .owner
        .borrow()
        .view()
        .active)
}

fn select_first(
    context: &egui::Context,
    host: &mut StorybookHost,
) -> TestResult<KucRootBindingReceipt> {
    input::render(context, host, Vec::new())?;
    input::render(context, host, input::key(egui::Key::ArrowDown))?;
    input::render(context, host, input::key(egui::Key::Enter))
}

fn assert_selected(host: &StorybookHost, path: &std::path::Path) -> TestResult {
    let owner = host.workspace.as_ref().ok_or("workspace")?.owner.borrow();
    let view = owner.view();
    assert!(
        matches!(view.active, ActiveDocumentView::Text { path: ref selected, .. } if selected == path)
    );
    assert!(!view.search_modal_open);
    assert_eq!(
        view.settings.settings()["workspace"]["open_tabs"]
            .as_array()
            .ok_or("saved tabs")?
            .last()
            .and_then(serde_json::Value::as_str),
        path.to_str()
    );
    Ok(())
}

fn assert_stable_receipts<const N: usize>(receipts: [&KucRootBindingReceipt; N]) {
    for receipt in receipts {
        assert!(receipt.consumed_once());
        assert_eq!(receipt.root_identity(), receipts[0].root_identity());
        assert!(!receipt.paint_plan_hash().is_empty());
    }
}
