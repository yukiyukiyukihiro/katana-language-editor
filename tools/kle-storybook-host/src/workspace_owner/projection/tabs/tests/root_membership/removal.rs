#![cfg(test)]

use super::{Scenario, TestResult, click, drive, unique_center};
use crate::{TextTabGroup, WorkspaceTabOutcome, WorkspaceTabRejection};
use katana_language_editor::HostProjectionProvider;

#[test]
fn stale_membership_removal_does_not_touch_reopened_tab() -> TestResult {
    let mut scenario = Scenario::new()?;
    scenario.remove_from_menu()?;
    reopen_in_replacement_group(&scenario)?;
    let before = scenario.owner.borrow().view().groups.groups().to_vec();
    assert!(before.iter().any(|group| {
        group
            .members
            .contains(&scenario.path.to_string_lossy().into_owned())
    }));
    let settings = scenario._directory.path().join("settings.json");
    let bytes = std::fs::read(&settings)?;
    assert!(scenario.provider.advance_workspace_update()?);
    assert!(!scenario.provider.advance_workspace_update()?);
    assert_eq!(scenario.owner.borrow().view().groups.groups(), before);
    assert_eq!(std::fs::read(settings)?, bytes);
    assert!(matches!(
        scenario.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::MembershipRemovalQueued(_),
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::UnknownTarget)
        ]
    ));
    Ok(())
}

fn reopen_in_replacement_group(scenario: &Scenario) -> TestResult {
    let mut owner = scenario.owner.borrow_mut();
    owner.force_close_document(0)?.binding_epoch?;
    owner
        .create_group_and_open(
            "Replacement".into(),
            "#4A90D9".into(),
            vec![scenario.path.clone()],
        )?
        .binding_epoch?;
    Ok(())
}

impl Scenario {
    pub(super) fn remove_from_menu(&mut self) -> TestResult {
        let before = self.owner.borrow().view().groups.groups().to_vec();
        let initial = drive(&self.context, &mut self.root, Vec::new())?;
        let tab = unique_center(&initial, "a.md", egui::accesskit::Role::Label)?;
        let menu = click(
            &self.context,
            &mut self.root,
            tab,
            egui::PointerButton::Secondary,
        )?;
        let remove = unique_center(&menu, "Remove from Group", egui::accesskit::Role::Button)?;
        click(
            &self.context,
            &mut self.root,
            remove,
            egui::PointerButton::Primary,
        )?;
        self.assert_pending_removal(&before)
    }

    fn assert_pending_removal(&self, before: &[TextTabGroup]) -> TestResult {
        assert_eq!(self.owner.borrow().view().groups.groups(), before);
        assert_eq!(
            self.owner.borrow().pending_tab_group_removal(),
            Some(self.path.as_path())
        );
        assert_eq!(std::fs::read(&self.path)?, self.bytes);
        Ok(())
    }

    pub(super) fn verify(&mut self) -> TestResult {
        assert!(self.provider.advance_workspace_update()?);
        assert!(self.owner.borrow().view().groups.groups().is_empty());
        assert_eq!(self.owner.borrow().view().raw_active_index, Some(0));
        assert_eq!(std::fs::read(&self.path)?, self.bytes);
        assert!(
            matches!(self.log.drain().as_slice(), [WorkspaceTabOutcome::MembershipRemovalQueued(path),
            WorkspaceTabOutcome::Group(operation)] if path == &self.path && operation.outcome.as_ref()
                .is_ok_and(|save| !save.attempts.is_empty() && !save.has_failed()))
        );
        let lease = self
            .provider
            .synchronize_lease()
            .map_err(|error| format!("refresh: {error:?}"))?;
        self.root
            .synchronize_with_lease(lease)
            .map_err(|error| error.to_string())?;
        drive(&self.context, &mut self.root, Vec::new())?;
        assert!(!self.provider.advance_workspace_update()?);
        assert!(self.log.drain().is_empty());
        self.verify_persistence()
    }

    fn verify_persistence(&self) -> TestResult {
        let borrowed = self.owner.borrow();
        let root_path = self.path.parent().ok_or("fixture root missing")?;
        let session = borrowed.context.store.workspace_state_path(root_path)?;
        let stored: serde_json::Value = serde_json::from_slice(&std::fs::read(session)?)?;
        assert_eq!(stored["groups"], serde_json::Value::Array(Vec::new()));
        Ok(())
    }
}
