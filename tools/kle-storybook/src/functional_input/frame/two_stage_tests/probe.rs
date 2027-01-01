#![cfg(test)]

use super::super::{HostState, host_state};
#[path = "errors.rs"]
mod errors;
#[path = "probe_callbacks.rs"]
mod probe_callbacks;
use crate::functional_cases::{ORIGINAL, SECONDARY};
use crate::host_types::StorybookHost;
use errors::{CombinedErrors, InputFailure, ProbeErrors};
use kle_storybook_host::WorkspaceAppOwner;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    error::Error,
    path::{Path, PathBuf},
    rc::Rc,
};
#[path = "workspace_files.rs"]
mod workspace_files;
use workspace_files::file_tree;
pub(super) type TestResult<T = ()> = Result<T, Box<dyn Error>>;
type CollectedObservations = (Result<(), InputFailure>, Vec<Snapshot>);
type Owner = Rc<RefCell<WorkspaceAppOwner>>;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub(super) active: HostState,
    pub(super) pending: Vec<PathBuf>,
    pub(super) files: BTreeMap<PathBuf, Vec<u8>>,
    pub(super) workspace: String,
}

struct Probe {
    owner: Owner,
    root: PathBuf,
    results: Vec<TestResult<Snapshot>>,
}

thread_local! {
    static PROBE: RefCell<Option<Probe>> = const { RefCell::new(None) };
    static MISSING: RefCell<Vec<Box<dyn Error>>> = const { RefCell::new(Vec::new()) };
}

fn capture(owner: &Owner, root: &Path) -> TestResult<Snapshot> {
    let active = host_state::capture(owner)?;
    let borrowed = owner.try_borrow()?;
    let view = borrowed.view();
    let workspace = format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
        view.documents,
        view.groups,
        view.tab_order,
        view.settings,
        view.workspace,
        view.document_error,
        view.settings_save_error,
        view.view_mode,
        view.search_modal_open,
        view.scroll_to_line,
        (view.pending_close_confirm, view.pending_close_raw_index)
    );
    Ok(Snapshot {
        active,
        pending: view.pending,
        files: file_tree(root)?,
        workspace,
    })
}

pub(super) struct Fixture {
    pub(super) host: StorybookHost,
    pub(super) owner: Owner,
    pub(super) root: PathBuf,
    _directory: tempfile::TempDir,
}

impl Fixture {
    pub(super) fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        std::fs::write(directory.path().join("document.md"), ORIGINAL)?;
        std::fs::write(directory.path().join("second.md"), SECONDARY)?;
        let root = std::fs::canonicalize(directory.path())?;
        let mut host = StorybookHost::functional_workspace(&root)?;
        host.prepare_input_case(&root)?;
        let owner = Rc::clone(&host.workspace.as_ref().ok_or("workspace missing")?.owner);
        Ok(Self {
            host,
            owner,
            root,
            _directory: directory,
        })
    }

    pub(super) fn run(
        &mut self,
        events: Vec<egui::Event>,
        discard: bool,
    ) -> Result<(), InputFailure> {
        let mut input = crate::functional_run::FunctionalRunState::input();
        input.events = events;
        self.run_input(input, discard)
    }

    pub(super) fn run_input(
        &mut self,
        input: egui::RawInput,
        discard: bool,
    ) -> Result<(), InputFailure> {
        self.start_probe();
        let context = self.host.functional_context().map_err(InputFailure::Run)?;
        probe_callbacks::observe_passes(&context, discard)?;
        self.host.input_frame(input, |_| Ok(()))
    }

    fn start_probe(&self) {
        MISSING.with(|missing| missing.borrow_mut().clear());
        PROBE.with(|slot| {
            *slot.borrow_mut() = Some(Probe {
                owner: Rc::clone(&self.owner),
                root: self.root.clone(),
                results: Vec::new(),
            })
        });
    }

    pub(super) fn observations(&self) -> TestResult<Vec<Snapshot>> {
        let probe = PROBE
            .with(|slot| slot.borrow_mut().take())
            .ok_or("probe missing")?;
        let mut snapshots = Vec::new();
        let mut errors = MISSING
            .with(|missing| std::mem::take(&mut *missing.borrow_mut()))
            .into_iter()
            .map(|error| (None, error))
            .collect::<Vec<_>>();
        for (index, result) in probe.results.into_iter().enumerate() {
            match result {
                Ok(snapshot) => snapshots.push(snapshot),
                Err(error) => errors.push((Some(index), error)),
            }
        }
        if !errors.is_empty() {
            return Err(Box::new(ProbeErrors(errors)));
        }
        if snapshots.is_empty() {
            return Err("no pass observations".into());
        }
        Ok(snapshots)
    }

    pub(super) fn collect(
        &self,
        result: Result<(), InputFailure>,
    ) -> TestResult<CollectedObservations> {
        match self.observations() {
            Ok(snapshots) => Ok((result, snapshots)),
            Err(probe) => Err(Box::new(CombinedErrors {
                probe,
                driver: result.err(),
            })),
        }
    }

    pub(super) fn capture(&self) -> TestResult<Snapshot> {
        capture(&self.owner, &self.root)
    }
}
