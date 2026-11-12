use super::{Fixture, StorybookHost, TestResult, input, open};
use crate::functional_input::ObservedFrame;
use crate::functional_run::FunctionalRunState;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
use kle_storybook_host::{
    ActiveDocumentView, SelectionIntent, WorkspaceDialogOutcome, WorkspaceViewMode,
};
use std::path::{Path, PathBuf};

mod evidence;

const BODY: &str = "first\njump marker\nlast\n";

#[test]
fn markdown_result_from_real_dialog_only_leaves_preview_mode_when_needed() -> TestResult {
    use WorkspaceViewMode::{CodeOnly, PreviewOnly, Split};
    for (initial, expected) in [
        (PreviewOnly, CodeOnly),
        (CodeOnly, CodeOnly),
        (Split, Split),
    ] {
        let (_fixture, mut host, path) = setup(initial)?;
        select_markdown_mode(&mut host)?;
        prepare_result(&mut host)?;
        assert_jump_once(&mut host, &path, initial, expected)?;
    }
    Ok(())
}

fn assert_jump_once(
    host: &mut StorybookHost,
    path: &Path,
    initial: WorkspaceViewMode,
    expected: WorkspaceViewMode,
) -> TestResult {
    let mut evidence = evidence::Capture::start(host, initial)?;
    let before = selected_result_count(host);
    let input = observe(host, input::key(egui::Key::Enter))?;
    assert_jump(host, path, expected)?;
    assert_eq!(selected_result_count(host), before + 1);
    if let Some(capture) = &mut evidence {
        capture.record_input(host, input)?;
    }
    let settled = observe(host, Vec::new())?;
    assert_eq!(selected_result_count(host), before + 1);
    if let Some(capture) = evidence {
        capture.finish(host, settled)?;
    }
    Ok(())
}

fn setup(mode: WorkspaceViewMode) -> TestResult<(Fixture, StorybookHost, PathBuf)> {
    let fixture = Fixture::new()?;
    let path = fixture.directory.path().join("jump target.md");
    std::fs::write(&path, BODY)?;
    let host = fixture.start(Vec::new())?;
    {
        let mut owner = host
            .workspace
            .as_ref()
            .ok_or("workspace")?
            .owner
            .borrow_mut();
        owner
            .select_document(&path, SelectionIntent::Foreground)?
            .binding_epoch?;
        owner.set_active_view_mode(mode)?.binding_epoch?;
        assert_eq!(owner.view().view_mode, mode);
    }
    open(&host)?;
    Ok((fixture, host, path))
}

fn select_markdown_mode(host: &mut StorybookHost) -> TestResult {
    send(host, Vec::new())?;
    let observed = host.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let tree = observed
        .accesskit
        .as_ref()
        .ok_or("missing workspace search AccessKit tree")?;
    send(host, vec![markdown_mode_click(tree)?])
}

fn markdown_mode_click(tree: &TreeUpdate) -> TestResult<egui::Event> {
    let mut matches = tree.nodes.iter().filter(|(_, node)| {
        node.label() == Some("Markdown content")
            && node.role() == Role::Button
            && node.supports_action(Action::Click)
            && !node.is_disabled()
            && !node.is_hidden()
    });
    let (target_node, _) = matches
        .next()
        .ok_or("missing enabled Markdown mode button")?;
    assert!(
        matches.next().is_none(),
        "Markdown mode button is ambiguous"
    );
    Ok(egui::Event::AccessKitActionRequest(ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: *target_node,
        data: None,
    }))
}

fn prepare_result(host: &mut StorybookHost) -> TestResult {
    send(host, vec![egui::Event::Text("jump marker".into())])?;
    send(host, Vec::new())?;
    send(host, input::key(egui::Key::ArrowDown))
}

fn send(host: &mut StorybookHost, events: Vec<egui::Event>) -> TestResult {
    observe(host, events).map(|_| ())
}

fn observe(host: &mut StorybookHost, events: Vec<egui::Event>) -> TestResult<ObservedFrame<()>> {
    let mut raw = FunctionalRunState::input();
    raw.events = events;
    Ok(host.input_observed_frame(raw, |_| Ok(()))?)
}

fn assert_jump(host: &StorybookHost, path: &Path, mode: WorkspaceViewMode) -> TestResult {
    let owner = host.workspace.as_ref().ok_or("workspace")?.owner.borrow();
    let view = owner.view();
    let ActiveDocumentView::Text {
        path: selected,
        state,
    } = view.active
    else {
        return Err("workspace result did not select a text document".into());
    };
    assert_eq!(selected, path);
    assert_eq!(state.text, BODY);
    assert!(!state.dirty);
    assert!(!view.search_modal_open);
    assert_eq!(view.view_mode, mode);
    assert_eq!(view.scroll_to_line, Some(1));
    assert_eq!(std::fs::read_to_string(path)?, BODY);
    Ok(())
}

fn selected_result_count(host: &StorybookHost) -> usize {
    host.diagnostics
        .delivered()
        .into_iter()
        .filter(|sample| {
            matches!(
                &sample.record,
                DiagnosticRecord::DialogEffect {
                    outcome: WorkspaceDialogOutcome::Selection(_),
                    ..
                }
            )
        })
        .count()
}
