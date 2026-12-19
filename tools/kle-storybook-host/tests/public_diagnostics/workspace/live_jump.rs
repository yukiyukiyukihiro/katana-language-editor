use super::{RootDispatch, TestResult, WorkspaceDiagnosticTarget, boot_workspace};
use crate::{RetainedDiagnostics, accesskit_click};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::{
    egui::text_command_surface::StatusDiagnosticsProjectionLease,
    molecule::{
        DiagnosticId, DiagnosticItem, DiagnosticLocation, DiagnosticSeverity, DiagnosticsList,
        DiagnosticsListEvent, DiagnosticsListOptions,
    },
    text_surface::TextSurfaceScrollRequestToken,
};
use kle_storybook_host::{
    SelectionIntent, WorkspaceDiagnosticNavigation, WorkspaceLeaseProvider, WorkspaceViewMode,
};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
};

const RULE: &str = "MD001";
const PARAGRAPHS: usize = 140;

#[test]
fn accesskit_diagnostic_click_scrolls_the_same_workspace_root() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("diagnostic.md");
    let text = long_document();
    std::fs::write(&path, &text)?;
    let target = prepare(directory.path(), path)?;
    let (mut root, mut provider, navigation, item) = workspace_root(&target)?;
    click_problem(&mut root, &item)?;
    provider
        .activate_diagnostic(navigation, &item.id)?
        .binding_epoch?;
    let lease = provider.synchronize_lease().map_err(debug)?;
    root.root.synchronize_projection(lease).map_err(debug)?;
    let token = target.pending_target()?;
    root.frame(Vec::new())?;
    assert_scroll(&mut root, &token)?;
    target.assert_jump(&text)?;
    assert_eq!(
        target.owner.borrow().view().view_mode,
        WorkspaceViewMode::CodeOnly
    );
    Ok(())
}

fn long_document() -> String {
    let body = "日本語と⭐️を含む本文。\n\n".repeat(PARAGRAPHS);
    format!("# Title\n\n{body}### Skipped heading\n\nThe document continues.\n")
}

fn prepare(workspace: &Path, file: PathBuf) -> TestResult<WorkspaceDiagnosticTarget> {
    let mut owner = boot_workspace(workspace)?;
    owner
        .select_document(&file, SelectionIntent::Background)?
        .binding_epoch?;
    assert!(matches!(
        owner.view().active,
        kle_storybook_host::ActiveDocumentView::None
    ));
    let report = owner.diagnostic_report()?;
    let line = report
        .diagnostics
        .iter()
        .find(|entry| entry.file == file && entry.rule_id == RULE)
        .ok_or("workspace did not report MD001")?
        .range
        .start_line;
    assert!(
        line > PARAGRAPHS,
        "target must start beyond the initial viewport"
    );
    Ok(WorkspaceDiagnosticTarget {
        owner: Rc::new(RefCell::new(owner)),
        file,
        line,
    })
}

fn diagnostic_item(
    navigation: &WorkspaceDiagnosticNavigation,
    target: &WorkspaceDiagnosticTarget,
) -> TestResult<DiagnosticItem> {
    let mut matching = navigation
        .rows()
        .iter()
        .filter(|row| row.diagnostic().file == target.file && row.diagnostic().rule_id == RULE);
    let row = matching.next().ok_or("workspace did not project MD001")?;
    assert!(
        matching.next().is_none(),
        "fixture has multiple MD001 diagnostics"
    );
    let diagnostic = row.diagnostic();
    assert_eq!(diagnostic.range.start_line, target.line);
    Ok(DiagnosticItem::new(
        row.id().as_str(),
        DiagnosticSeverity::Warning,
        &diagnostic.message,
        DiagnosticLocation::new(
            "diagnostic.md",
            u32::try_from(target.line)?,
            u32::try_from(diagnostic.range.start_column)?,
        ),
    ))
}

fn workspace_root(
    target: &WorkspaceDiagnosticTarget,
) -> TestResult<(
    RetainedDiagnostics,
    WorkspaceLeaseProvider,
    WorkspaceDiagnosticNavigation,
    DiagnosticItem,
)> {
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&target.owner));
    let lease = provider.retain_lease().map_err(debug)?;
    let navigation = provider.diagnostic_navigation()?;
    let item = diagnostic_item(&navigation, target)?;
    let list = DiagnosticsList::new("Problems")
        .option(DiagnosticsListOptions {
            navigate_on_activation: true,
            ..DiagnosticsListOptions::default()
        })
        .item(item.clone());
    let projection = StatusDiagnosticsProjectionLease::new().with_diagnostics_list(list);
    Ok((
        RetainedDiagnostics::with_lease(lease.with_status_diagnostics(projection))?,
        provider,
        navigation,
        item,
    ))
}

fn click_problem(root: &mut RetainedDiagnostics, item: &DiagnosticItem) -> TestResult {
    let ready = Rc::new(Cell::new(false));
    root.dispatch = queue_jump(Rc::clone(&ready), item.id.clone());
    let node = root.target(&format!("Warning: {}", item.message))?;
    root.frame(vec![accesskit_click(node)])?;
    assert!(ready.replace(false));
    assert_eq!(
        root.dispatch.diagnostics,
        [
            DiagnosticsListEvent::DiagnosticSelected {
                id: item.id.clone()
            },
            DiagnosticsListEvent::NavigateRequested {
                id: item.id.clone()
            },
        ]
    );
    Ok(())
}

fn queue_jump(ready: Rc<Cell<bool>>, expected: DiagnosticId) -> RootDispatch {
    RootDispatch::with_diagnostics_handler(move |event| {
        if let DiagnosticsListEvent::NavigateRequested { id } = event
            && (id != &expected || ready.replace(true))
        {
            return Err("unexpected or duplicate diagnostic navigation".into());
        }
        Ok(())
    })
}

fn assert_scroll(
    root: &mut RetainedDiagnostics,
    token: &TextSurfaceScrollRequestToken,
) -> TestResult {
    let [ack] = root.dispatch.scroll_acks.as_slice() else {
        return Err("expected exactly one KUC scroll acknowledgement".into());
    };
    assert!(ack.scroll_y > 0);
    assert!(ack.target_bounds.is_some());
    assert_eq!(&ack.token, token);
    root.frame(Vec::new())?;
    assert_eq!(root.dispatch.scroll_acks.len(), 1);
    assert_eq!(&root.dispatch.scroll_acks[0].token, token);
    Ok(())
}

fn debug(error: impl std::fmt::Debug) -> Box<dyn std::error::Error> {
    format!("{error:?}").into()
}
