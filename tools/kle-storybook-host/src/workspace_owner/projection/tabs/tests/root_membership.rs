#![cfg(test)]

use super::TestResult;
use crate::workspace_owner::tests::fixture::Fixture;
use crate::{WorkspaceAppOwner, WorkspaceLeaseProvider, WorkspaceTabLog};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory,
};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

use crate::search_navigation::rendered_root_tests::support::render;

#[path = "root_membership/ax_diagnostic.rs"]
mod ax_diagnostic;

#[path = "create_menu.rs"]
mod create_menu;

#[path = "group_popup.rs"]
mod group_popup;

#[path = "inline_root.rs"]
mod inline_root;

#[path = "retained_rename.rs"]
mod retained_rename;

#[path = "root_collapse.rs"]
mod root_collapse;

#[path = "root_pin.rs"]
mod root_pin;

#[path = "root_close.rs"]
mod root_close;

#[path = "root_restore.rs"]
mod root_restore;

#[path = "root_membership/restart.rs"]
mod restart;

#[path = "root_membership/root_drag.rs"]
mod root_drag;

#[path = "root_membership/removal.rs"]
mod removal;

#[path = "root_membership/addition.rs"]
mod addition;

#[path = "root_membership/phase_input.rs"]
mod phase_input;

#[path = "root_membership/document_search_session.rs"]
mod document_search_session;

fn drive(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    events: Vec<egui::Event>,
) -> TestResult<egui::FullOutput> {
    render::render(context, root, events).map(|(_, output)| output)
}

struct Scenario {
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    provider: WorkspaceLeaseProvider,
    root: EguiTextCommandSurfaceHostRoot,
    log: WorkspaceTabLog,
    context: egui::Context,
    path: PathBuf,
    bytes: Vec<u8>,
    _directory: tempfile::TempDir,
}

#[test]
fn public_root_context_menu_removes_membership_without_editing_document() -> TestResult {
    let mut scenario = Scenario::new()?;
    scenario.remove_from_menu()?;
    scenario.verify()
}

impl Scenario {
    fn new() -> TestResult<Self> {
        let fixture = Fixture::new(Some(0), false)?;
        Self::from_fixture(fixture)
    }

    fn from_fixture(fixture: Fixture) -> TestResult<Self> {
        let path = fixture.paths[0].clone();
        let bytes = std::fs::read(&path)?;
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
            path,
            bytes,
            _directory: fixture.directory,
        })
    }
}

fn unique_center(
    output: &egui::FullOutput,
    label: &str,
    role: egui::accesskit::Role,
) -> TestResult<egui::Pos2> {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    unique_center_in_tree(tree, label, role)
}

fn unique_center_in_tree(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
    role: egui::accesskit::Role,
) -> TestResult<egui::Pos2> {
    let mut matches = tree.nodes.iter().filter_map(|(_, node)| {
        (node.role() == role && ax_diagnostic::node_label(node) == Some(label))
            .then(|| node.bounds())
            .flatten()
    });
    let rect = matches
        .next()
        .ok_or_else(|| ax_diagnostic::missing_control(tree, role, label))?;
    assert!(matches.next().is_none(), "AX control must be unique");
    assert!(
        [rect.x0, rect.y0, rect.x1, rect.y1]
            .iter()
            .all(|value| value.is_finite())
    );
    assert!(rect.x0 < rect.x1 && rect.y0 < rect.y1);
    Ok(egui::Pos2::new(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    ))
}

fn click(
    context: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    pos: egui::Pos2,
    button: egui::PointerButton,
) -> TestResult<egui::FullOutput> {
    drive(context, root, vec![egui::Event::PointerMoved(pos)])?;
    drive(
        context,
        root,
        vec![egui::Event::PointerButton {
            pos,
            button,
            pressed: true,
            modifiers: Default::default(),
        }],
    )?;
    drive(
        context,
        root,
        vec![egui::Event::PointerButton {
            pos,
            button,
            pressed: false,
            modifiers: Default::default(),
        }],
    )
}
