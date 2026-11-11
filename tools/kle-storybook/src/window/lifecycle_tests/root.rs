use super::{Fixture, TestResult, input};
use katana_language_editor_egui::KucRootBindingReceipt;
use kle_storybook_host::{ActiveDocumentView, SelectionIntent};

#[test]
fn same_injected_root_survives_text_unloaded_none_with_real_kuc_receipts() -> TestResult {
    let mut fixture = Fixture::new()?;
    let context = egui::Context::default();
    let first = render_root(&mut fixture, &context)?;
    fixture.enqueue(&[1, 2])?;
    fixture.frame(&context, false)?;
    fixture.make_unloaded()?;
    assert!(matches!(
        fixture.owner()?.view().active,
        ActiveDocumentView::Unloaded { .. }
    ));
    let unloaded = render_root(&mut fixture, &context)?;
    fixture.close_all()?;
    let empty = render_root(&mut fixture, &context)?;
    for receipt in [&unloaded, &empty] {
        assert!(receipt.consumed_once());
        assert_eq!(receipt.root_identity(), first.root_identity());
    }
    assert_eq!(fixture.owner()?.view().active, ActiveDocumentView::None);
    Ok(())
}

impl Fixture {
    fn make_unloaded(&self) -> TestResult {
        let workspace = self.app.host.workspace.as_ref().ok_or("workspace")?;
        std::fs::rename(
            &self.paths[2],
            self.directory.path().join("unreadable.saved"),
        )?;
        workspace
            .owner
            .try_borrow_mut()?
            .select_document(&self.paths[2], SelectionIntent::Foreground)?;
        Ok(())
    }

    fn close_all(&self) -> TestResult {
        let workspace = self.app.host.workspace.as_ref().ok_or("workspace")?;
        workspace
            .owner
            .try_borrow_mut()?
            .close_documents_bulk(kle_storybook_host::WorkspaceBulkClose::All)?;
        Ok(())
    }
}

fn render_root(
    fixture: &mut Fixture,
    context: &egui::Context,
) -> TestResult<KucRootBindingReceipt> {
    let mut result = None;
    let output = context.run_ui(input(), |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            result = Some(fixture.app.host.show_interactive(ui))
        });
    });
    output.drop_without_applying_deltas();
    Ok(result.ok_or("KUC root not shown")??)
}
