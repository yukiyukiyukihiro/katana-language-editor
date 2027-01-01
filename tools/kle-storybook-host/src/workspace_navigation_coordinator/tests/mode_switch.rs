use super::support::{TestResult, existing_documents, hit, with_fs};
use crate::{Activation, WorkspaceViewMode as Mode};
use std::rc::Rc;

#[test]
fn successful_switches_apply_only_the_target_mode_for_every_mode_pair() -> TestResult {
    with_fs(|root| {
        for source in [Mode::PreviewOnly, Mode::CodeOnly, Mode::Split] {
            assert_target_modes(root, source)?;
        }
        Ok(())
    })
}

fn assert_target_modes(root: &std::path::Path, source: Mode) -> TestResult {
    for target in [Mode::PreviewOnly, Mode::CodeOnly, Mode::Split] {
        assert_switch(root, source, target, false)?;
        assert_switch(root, source, target, true)?;
    }
    Ok(())
}

fn assert_switch(root: &std::path::Path, source: Mode, target: Mode, markdown: bool) -> TestResult {
    let mut loaded = existing_documents(root)?;
    loaded.coordinator.set_active_view_mode(target);
    loaded
        .coordinator
        .select_markdown_hit(&hit(&loaded.first, 11, 0..0), false)?;
    loaded.coordinator.set_active_view_mode(source);
    loaded.coordinator.set_search_modal_open(true);
    let before = [loaded.first_host.state(), loaded.second_host.state()];
    let result = if markdown {
        loaded
            .coordinator
            .select_markdown_hit(&hit(&loaded.second, 19, 0..0), false)?
    } else {
        loaded.coordinator.select_filename(&loaded.second, false)?
    };
    assert_eq!(result, Activation::Reused);
    assert_switch_effects(&loaded, source, target, markdown)?;
    assert_eq!(
        [loaded.first_host.state(), loaded.second_host.state()],
        before
    );
    loaded.assert_disk_unchanged()
}

fn assert_switch_effects(
    loaded: &super::support::ExistingDocuments,
    source: Mode,
    target: Mode,
    markdown: bool,
) -> TestResult {
    let coordinator = &loaded.coordinator;
    let expected = if markdown && target == Mode::PreviewOnly {
        Mode::CodeOnly
    } else {
        target
    };
    assert_eq!(coordinator.active_view_mode(), expected);
    assert_eq!(coordinator.path_view_mode(&loaded.first), Some(source));
    assert_eq!(coordinator.view_modes.len(), 2);
    assert_eq!(coordinator.scroll_to_line(), markdown.then_some(19));
    assert!(!coordinator.search_modal_open());
    assert_eq!(coordinator.active_path(), Some(loaded.second.as_path()));
    assert_eq!(
        coordinator.paths().collect::<Vec<_>>(),
        vec![loaded.first.as_path(), loaded.second.as_path()]
    );
    let active = coordinator.active_host().ok_or("active host")?;
    assert!(Rc::ptr_eq(&active.shared(), &loaded.second_host.shared()));
    Ok(())
}
