use super::{Scenario, TestResult, snapshot::Snapshot};
use crate::{TextReorderOutcome, WorkspaceTabOutcome};
use serde_json::Value;
use std::path::PathBuf;

const EXPECTED_ACTIVE_INDEX: usize = 2;
const EXPECTED_REPORT_COUNT: usize = 1;
const EXPECTED_RAW_NAMES: [&str; 3] = ["missing.md", "b.md", "a.md"];

#[path = "checks/persistence.rs"]
mod persistence;

pub(super) struct Checks {
    snapshot: Snapshot,
    root: PathBuf,
    settings: Value,
    pins: Vec<(PathBuf, bool)>,
}

impl Checks {
    pub(super) fn capture(scenario: &Scenario) -> TestResult<Self> {
        let root = scenario
            .path
            .parent()
            .ok_or("fixture root missing")?
            .to_owned();
        let settings = serde_json::from_slice(&std::fs::read(root.join("settings.json"))?)?;
        Ok(Self {
            snapshot: Snapshot::capture(scenario)?,
            root,
            settings,
            pins: scenario
                .owner
                .borrow()
                .view()
                .documents
                .into_iter()
                .map(|document| (document.path, document.pinned))
                .collect(),
        })
    }

    pub(super) fn queued(&self, scenario: &Scenario) -> TestResult {
        self.unchanged(scenario)?;
        let outcomes = scenario.log.drain();
        assert!(
            matches!(
                outcomes.as_slice(),
                [
                    WorkspaceTabOutcome::DragStarted,
                    WorkspaceTabOutcome::ReorderQueued
                ]
            ),
            "unexpected actual drag outcomes: {outcomes:?}"
        );
        Ok(())
    }

    pub(super) fn apply(scenario: &mut Scenario) -> TestResult {
        assert!(scenario.provider.advance_workspace_update()?);
        let outcomes = scenario.log.drain();
        assert_eq!(outcomes.len(), EXPECTED_REPORT_COUNT);
        let outcome = outcomes
            .into_iter()
            .next()
            .ok_or("missing reorder report")?;
        let WorkspaceTabOutcome::ReorderReport(operation) = outcome else {
            return Err("expected exactly one reorder report".into());
        };
        operation.binding_epoch?;
        let report = operation.outcome?;
        assert_eq!(report.model_outcome, TextReorderOutcome::MoveProcessed);
        let save = report.persistence?;
        assert!(!save.attempts.is_empty());
        assert!(!save.has_failed());
        Ok(())
    }

    pub(super) fn applied(&self, scenario: &Scenario) -> TestResult {
        self.applied_layout(scenario, EXPECTED_RAW_NAMES, EXPECTED_ACTIVE_INDEX, &[])
    }

    pub(super) fn applied_pinned(&self, scenario: &Scenario) -> TestResult {
        self.applied_layout(scenario, ["a.md", "missing.md", "b.md"], 0, &[])
    }

    pub(super) fn applied_collapsed(&self, scenario: &Scenario) -> TestResult {
        self.applied_layout(
            scenario,
            ["a.md", "b.md", "missing.md"],
            1,
            self.snapshot.groups(),
        )
    }

    pub(super) fn applied_virtual(
        &self,
        scenario: &Scenario,
        path: &std::path::Path,
    ) -> TestResult {
        self.applied_paths(
            scenario,
            [
                self.root.join("missing.md"),
                self.root.join("b.md"),
                path.to_owned(),
            ],
            EXPECTED_ACTIVE_INDEX,
            &[],
        )
    }

    fn applied_layout(
        &self,
        scenario: &Scenario,
        names: [&str; 3],
        active: usize,
        groups: &[crate::TextTabGroup],
    ) -> TestResult {
        self.applied_paths(
            scenario,
            names.map(|name| self.root.join(name)),
            active,
            groups,
        )
    }

    fn applied_paths(
        &self,
        scenario: &Scenario,
        expected: [PathBuf; 3],
        active: usize,
        groups: &[crate::TextTabGroup],
    ) -> TestResult {
        let owner = scenario.owner.borrow();
        let view = owner.view();
        for document in &view.documents {
            assert!(
                self.pins
                    .contains(&(document.path.clone(), document.pinned))
            );
        }
        let actual = view
            .documents
            .into_iter()
            .map(|document| document.path)
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        assert_eq!(view.raw_active_index, Some(active));
        assert_eq!(view.groups.groups(), groups);
        self.snapshot.content_unchanged(scenario)?;
        self.saved(scenario, &expected, active, groups)
    }

    pub(super) fn no_update(scenario: &mut Scenario) -> TestResult {
        assert!(!scenario.provider.advance_workspace_update()?);
        assert!(scenario.log.drain().is_empty());
        Ok(())
    }

    pub(super) fn unchanged(&self, scenario: &Scenario) -> TestResult {
        self.snapshot.unchanged(scenario)
    }
}
