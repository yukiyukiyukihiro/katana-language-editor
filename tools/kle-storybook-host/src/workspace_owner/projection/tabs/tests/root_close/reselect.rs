use super::{Bulk, Scenario, TestResult, choose, synchronize, verify_receipts};
use std::path::Path;

const TEXT: &str = "\u{65e5}\u{672c}\u{8a9e}\u{2b50}\u{fe0f}\n";

#[test]
fn public_menu_close_left_loads_the_retained_tab_on_the_same_root() -> TestResult {
    exercise_close("Close Tabs to Left", "missing.md", 1, Some(Bulk::Left(1)))
}

#[test]
fn public_menu_single_close_loads_the_retained_tab_on_the_same_root() -> TestResult {
    exercise_close("Close", "a.md", 0, None)
}

fn exercise_close(label: &str, anchor: &str, anchor_slot: usize, bulk: Option<Bulk>) -> TestResult {
    let mut scenario = Scenario::new()?;
    let retained = scenario.path.with_file_name("missing.md");
    std::fs::write(&retained, TEXT)?;
    let identity = tab_identity(&scenario, 1)?;
    let queued_identity = tab_identity(&scenario, anchor_slot)?;
    let before = scenario.owner.borrow().view().documents;
    assert!(!before[1].loaded);
    choose(&mut scenario, label, anchor)?;
    assert_eq!(scenario.owner.borrow().view().documents, before);
    assert!(scenario.provider.advance_workspace_update()?);
    verify_receipts(&scenario, queued_identity, bulk)?;
    assert_active(&scenario, &retained, identity)?;
    assert_editor(&mut scenario)?;
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    assert_eq!(std::fs::read(&retained)?, TEXT.as_bytes());
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    Ok(())
}

fn tab_identity(scenario: &Scenario, slot: usize) -> TestResult<uuid::Uuid> {
    scenario
        .owner
        .borrow()
        .coordinator
        .registry_for_owner()
        .owner_tab_record(slot)
        .map(|(identity, _, _)| identity)
        .ok_or_else(|| "tab record missing".into())
}

fn assert_active(scenario: &Scenario, retained: &Path, identity: uuid::Uuid) -> TestResult {
    assert_eq!(tab_identity(scenario, 0)?, identity);
    let owner = scenario.owner.borrow();
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(0));
    assert!(matches!(view.active,
        crate::ActiveDocumentView::Text { path, state }
        if path == retained && state.text == TEXT && !state.dirty
    ));
    Ok(())
}

fn assert_editor(scenario: &mut Scenario) -> TestResult {
    let output = synchronize(scenario)?;
    super::accessibility::verify_tab_roles(&output, &["missing.md", "b.md"])?;
    super::accessibility::verify_editor_text(&output, TEXT)
}
