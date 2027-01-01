use super::{BootstrapEvent, RestorePlan, WorkspaceBootstrapReport};
use std::collections::HashSet;

pub(super) fn filter(plan: &mut RestorePlan, report: &mut WorkspaceBootstrapReport) {
    plan.tabs.retain(|(path, _)| {
        let exists = path.exists();
        report.events.push(BootstrapEvent::Exists {
            path: path.clone(),
            exists,
        });
        exists
    });
    let existing: HashSet<String> = plan
        .tabs
        .iter()
        .map(|(path, _)| path.display().to_string())
        .collect();
    for group in &mut plan.groups {
        group.members.retain(|path| existing.contains(path));
    }
    plan.groups.retain(|group| !group.members.is_empty());
    report.events.push(BootstrapEvent::GroupsPruned);
}
