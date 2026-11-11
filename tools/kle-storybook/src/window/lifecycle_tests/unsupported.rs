use super::{Fixture, TestResult};
use kle_storybook_host::{ActiveDocumentView, DocumentSelectionOutcome, SelectionIntent};

#[test]
fn unsupported_active_record_remains_legal_readonly_and_window_survives() -> TestResult {
    let mut fixture = Fixture::new()?;
    let asset = fixture.directory.path().join("asset.png");
    std::fs::write(&asset, b"not a text document")?;
    queue_asset(&fixture, &asset)?;
    let context = egui::Context::default();
    fixture.frame(&context, false)?;
    {
        let workspace = fixture.app.host.workspace.as_ref().ok_or("workspace")?;
        let result = workspace
            .owner
            .try_borrow_mut()?
            .select_document(&asset, SelectionIntent::Foreground)?;
        assert!(matches!(
            result.outcome.outcome,
            DocumentSelectionOutcome::Unsupported(_)
        ));
    }
    fixture.frame(&context, true)?;
    assert_eq!(
        fixture.owner()?.view().active,
        ActiveDocumentView::Unloaded {
            path: asset.clone()
        }
    );
    assert_eq!(std::fs::read(asset)?, b"not a text document");
    Ok(())
}

fn queue_asset(fixture: &Fixture, asset: &std::path::Path) -> TestResult {
    let workspace = fixture.app.host.workspace.as_ref().ok_or("workspace")?;
    let result = workspace
        .owner
        .try_borrow_mut()?
        .add_group_and_open("demo", vec![fixture.paths[1].clone(), asset.into()])?;
    result.binding_epoch?;
    result.outcome.save_before_open?;
    Ok(())
}
