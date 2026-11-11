#![cfg(test)]

use super::{StorybookHost, TestResult};
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use kle_storybook_host::{GroupLifecycleAction, WorkspaceAppOwner};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

mod driver;

struct Scenario {
    host: StorybookHost,
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    group: String,
    document: PathBuf,
    _directory: tempfile::TempDir,
}

impl Scenario {
    fn new() -> TestResult<Self> {
        let directory = tempfile::tempdir()?;
        std::fs::write(directory.path().join("document.md"), "日本語⭐️\n")?;
        let document = std::fs::canonicalize(directory.path().join("document.md"))?;
        let mut host = StorybookHost::functional_workspace(directory.path())?;
        let owner = Rc::clone(&host.workspace.as_ref().ok_or("workspace missing")?.owner);
        let operation = owner.try_borrow_mut()?.create_group_and_open(
            "before".into(),
            "#4A90D9".into(),
            vec![document.clone()],
        )?;
        operation.binding_epoch?;
        operation.outcome.dispatch.save_before_open?;
        let group = operation.outcome.group_id;
        host.probe_functional_frame()?;
        Ok(Self {
            host,
            owner,
            group,
            document,
            _directory: directory,
        })
    }

    fn queue_rename(&self) -> TestResult {
        self.owner
            .try_borrow_mut()?
            .queue_group_popup_action(GroupLifecycleAction::Rename {
                id: self.group.clone(),
                name: "after".into(),
            })?;
        Ok(())
    }

    fn name(&self) -> TestResult<String> {
        self.owner
            .try_borrow()?
            .view()
            .groups
            .groups()
            .iter()
            .find(|group| group.id == self.group)
            .map(|group| group.name.clone())
            .ok_or_else(|| "group missing".into())
    }

    fn tab_receipts(&self) -> usize {
        self.host
            .diagnostics
            .delivered()
            .into_iter()
            .filter(|sample| matches!(sample.record, DiagnosticRecord::TabEffect { .. }))
            .count()
    }
}

#[test]
fn pending_owner_action_is_consumed_before_the_next_pass_paints() -> TestResult {
    let mut scenario = Scenario::new()?;
    let before = scenario.tab_receipts();
    scenario.queue_rename()?;
    assert_eq!(scenario.name()?, "before");
    scenario.host.probe_functional_frame()?;
    assert_eq!(scenario.name()?, "after");
    assert!(
        scenario
            .owner
            .try_borrow()?
            .pending_group_popup_action()
            .is_none()
    );
    assert_eq!(scenario.tab_receipts(), before + 1);
    scenario.host.probe_functional_frame()?;
    assert_eq!(scenario.tab_receipts(), before + 1);
    assert_eq!(std::fs::read_to_string(&scenario.document)?, "日本語⭐️\n");
    Ok(())
}

#[test]
fn discard_repass_consumes_pending_action_without_repolling_background_open() -> TestResult {
    let mut scenario = Scenario::new()?;
    let before = scenario.tab_receipts();
    let observations = driver::discarded_run(&mut scenario)?;
    assert_eq!(observations.len(), 2);
    assert_eq!(observations[0].0, observations[1].0);
    assert!(observations[0].1);
    assert!(!observations[1].1);
    assert_eq!(observations[0].2, "before");
    assert_eq!(observations[1].2, "after");
    assert_eq!(scenario.tab_receipts(), before + 1);
    assert_eq!(std::fs::read_to_string(&scenario.document)?, "日本語⭐️\n");
    Ok(())
}

#[test]
fn dropping_the_window_without_another_pass_does_not_flush_pending_action() -> TestResult {
    let scenario = Scenario::new()?;
    scenario.queue_rename()?;
    let owner = Rc::clone(&scenario.owner);
    let before = std::fs::read(&scenario.document)?;
    drop(scenario.host);
    let borrowed = owner.try_borrow()?;
    assert!(borrowed.pending_group_popup_action().is_some());
    let group = borrowed
        .view()
        .groups
        .groups()
        .iter()
        .find(|group| group.id == scenario.group)
        .ok_or("group missing")?;
    assert_eq!(group.name, "before");
    assert_eq!(std::fs::read(&scenario.document)?, before);
    Ok(())
}
