#![cfg(test)]

use super::TestResult;
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{WorkspaceAppOwner, WorkspaceLeaseProvider, WorkspaceTabLog, WorkspaceTabOutcome};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory,
};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

use crate::search_navigation::rendered_root_tests::support::render;

mod activity;

fn drive(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> TestResult<egui::FullOutput> {
    render::render(context, root, events).map(|(_, output)| output)
}

pub(super) struct RootCase {
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    provider: WorkspaceLeaseProvider,
    root: EguiTextCommandSurfaceHostRoot,
    log: WorkspaceTabLog,
    context: egui::Context,
    document_files: Vec<(PathBuf, Vec<u8>)>,
    _directory: tempfile::TempDir,
}

#[test]
fn public_root_navigation_wraps_raw_order_and_preserves_inactive_state() -> TestResult {
    for (active, label, expected) in [
        (Some(0), "Previous tab", Some(2)),
        (Some(2), "Next tab", Some(0)),
        (None, "Next tab", None),
    ] {
        let mut case = RootCase::new(active)?;
        case.click_button(label)?;
        case.verify_selection(expected)?;
    }
    Ok(())
}

impl RootCase {
    pub(super) fn new(active: Option<usize>) -> TestResult<Self> {
        let fixture = Fixture::new(active, false)?;
        let document_files = [0, 2, 3, 4]
            .into_iter()
            .map(|index| {
                let path = fixture.paths[index].clone();
                std::fs::read(&path).map(|bytes| (path, bytes))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let owner = Rc::new(RefCell::new(fixture.owner));
        let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        let log = provider.tab_effect_log()?;
        let lease = provider
            .retain_lease()
            .map_err(|error| format!("lease: {error:?}"))?;
        let root = EguiTextCommandSurfaceRootFactory::new()
            .retain_with_lease(lease)
            .map_err(|error| error.to_string())?;
        let context = egui::Context::default();
        context.enable_accesskit();
        Ok(Self {
            owner,
            provider,
            root,
            log,
            context,
            document_files,
            _directory: fixture.directory,
        })
    }

    pub(super) fn click_button(&mut self, label: &str) -> TestResult {
        let before = self.owner.borrow().view().raw_active_index;
        let output = drive(&self.context, &mut self.root, Vec::new())?;
        let point = control_center(&output, label)?;
        drive(
            &self.context,
            &mut self.root,
            vec![egui::Event::PointerMoved(point)],
        )?;
        for pressed in [true, false] {
            drive(
                &self.context,
                &mut self.root,
                vec![egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
            )?;
        }
        self.assert_not_applied(before)
    }

    pub(super) fn verify_selection(&mut self, expected: Option<usize>) -> TestResult {
        let pending = self
            .owner
            .borrow()
            .pending_tab_selection()
            .map(std::path::Path::to_path_buf);
        assert_eq!(
            self.provider.advance_workspace_update()?,
            expected.is_some()
        );
        assert_eq!(self.owner.borrow().view().raw_active_index, expected);
        self.assert_selection_receipts(expected.is_some(), pending.as_ref())?;
        self.refresh_selection(expected)
    }

    fn assert_selection_receipts(&self, applied: bool, pending: Option<&PathBuf>) -> TestResult {
        let records = self.log.drain();
        match (applied, records.as_slice()) {
            (
                true,
                [
                    WorkspaceTabOutcome::SelectionQueued(path),
                    WorkspaceTabOutcome::Selection(_),
                ],
            ) if Some(path) == pending => {}
            (false, [WorkspaceTabOutcome::Unchanged]) => {}
            _ => return Err(format!("unexpected tab outcome records: {records:?}").into()),
        }
        Ok(())
    }

    fn refresh_selection(&mut self, expected: Option<usize>) -> TestResult {
        self.root
            .synchronize_with_lease(
                self.provider
                    .synchronize_lease()
                    .map_err(|error| format!("refresh: {error:?}"))?,
            )
            .map_err(|error| error.to_string())?;
        drive(&self.context, &mut self.root, Vec::new())?;
        assert_eq!(self.owner.borrow().view().raw_active_index, expected);
        assert!(self.log.drain().is_empty());
        for (path, bytes) in &self.document_files {
            assert_eq!(&std::fs::read(path)?, bytes);
        }
        Ok(())
    }

    fn assert_not_applied(&self, before: Option<usize>) -> TestResult {
        assert_eq!(self.owner.borrow().view().raw_active_index, before);
        for (path, bytes) in &self.document_files {
            assert_eq!(&std::fs::read(path)?, bytes);
        }
        Ok(())
    }
}

fn control_center(output: &egui::FullOutput, label: &str) -> TestResult<egui::Pos2> {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    let mut candidates = tree.nodes.iter().filter_map(|(_, node)| {
        (node.role() == egui::accesskit::Role::Button && ax_label(node) == Some(label))
            .then(|| node.bounds())
            .flatten()
    });
    let bounds = candidates.next().ok_or("button missing")?;
    assert!(candidates.next().is_none(), "button must be unique");
    assert!(
        [bounds.x0, bounds.y0, bounds.x1, bounds.y1]
            .iter()
            .all(|value| value.is_finite())
    );
    assert!(bounds.x0 < bounds.x1 && bounds.y0 < bounds.y1);
    Ok(egui::Pos2::new(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    ))
}

fn ax_label(node: &egui::accesskit::Node) -> Option<&str> {
    node.label()
}
