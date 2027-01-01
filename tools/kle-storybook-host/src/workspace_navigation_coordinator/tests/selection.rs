use super::support::{TestResult, hit, reversed, with_fs, write};
use crate::{Activation, WorkspaceNavigationCoordinator as Coordinator, WorkspaceViewMode as Mode};
use std::fs;

#[test]
fn empty_filename_gate_and_markdown_outer_effects() -> TestResult {
    with_fs(|root| {
        let path = write(root, "page.md", b"original")?;
        let mut coordinator = Coordinator::new();
        assert_eq!(coordinator.open_count(), 0);
        assert_eq!(coordinator.active_view_mode(), Mode::PreviewOnly);
        coordinator.set_active_view_mode(Mode::Split);
        coordinator.set_search_modal_open(true);
        coordinator.select_markdown_hit(&hit(&path, 8, reversed(1, 0)), false)?;
        assert_eq!(coordinator.active_view_mode(), Mode::CodeOnly);
        fs::remove_file(&path)?;
        coordinator.set_search_modal_open(true);
        assert_eq!(
            coordinator.select_filename(&path, false)?,
            Activation::Missing
        );
        assert!(coordinator.search_modal_open());
        assert_eq!(coordinator.scroll_to_line(), Some(8));
        Ok(())
    })
}

#[test]
fn filename_switch_uses_target_raw_path_mode_and_resets_line() -> TestResult {
    with_fs(|root| {
        let first = write(root, "first.md", b"first")?;
        let second = write(root, "second.md", b"second")?;
        let mut coordinator = Coordinator::new();
        coordinator.select_filename(&first, false)?;
        coordinator.select_markdown_hit(&hit(&second, usize::MAX, reversed(9, 1)), true)?;
        assert_eq!(coordinator.scroll_to_line(), Some(usize::MAX));
        coordinator.select_filename(&first, true)?;
        assert_eq!(coordinator.active_view_mode(), Mode::PreviewOnly);
        assert_eq!(coordinator.scroll_to_line(), None);
        assert_first_mode_survives_switches(&mut coordinator, &first, &second)?;
        Ok(())
    })
}

fn assert_first_mode_survives_switches(
    coordinator: &mut Coordinator,
    first: &std::path::Path,
    second: &std::path::Path,
) -> TestResult {
    coordinator.set_active_view_mode(Mode::CodeOnly);
    coordinator.select_filename(second, false)?;
    coordinator.select_filename(first, false)?;
    assert_eq!(coordinator.active_view_mode(), Mode::CodeOnly);
    coordinator.set_active_view_mode(Mode::Split);
    coordinator.select_markdown_hit(&hit(first, 1, reversed(usize::MAX, 0)), true)?;
    assert_eq!(coordinator.active_view_mode(), Mode::Split);
    coordinator.select_filename(first, false)?;
    assert_eq!(coordinator.active_view_mode(), Mode::Split);
    assert_eq!(coordinator.scroll_to_line(), Some(1));
    Ok(())
}
