use super::{Checks, Scenario, TestResult};
use serde_json::Value;
use std::path::PathBuf;

impl Checks {
    pub(super) fn saved(
        &self,
        scenario: &Scenario,
        paths: &[PathBuf],
        active: usize,
        groups: &[crate::TextTabGroup],
    ) -> TestResult {
        let persisted = persistent_paths(paths);
        let mut expected = self.settings.clone();
        expected["workspace"]["open_tabs"] = serde_json::to_value(&persisted)?;
        expected["workspace"]["active_tab_idx"] = Value::from(active);
        let actual: Value =
            serde_json::from_slice(&std::fs::read(self.root.join("settings.json"))?)?;
        assert_eq!(actual, expected);
        let owner = scenario.owner.borrow();
        assert_eq!(owner.view().settings.settings(), expected);
        let session = owner.context.store.workspace_state_path(&self.root)?;
        let saved: Value = serde_json::from_slice(&std::fs::read(session)?)?;
        assert_eq!(saved["groups"], serde_json::to_value(groups)?);
        assert_eq!(saved["tabs"], self.saved_tabs(&persisted)?);
        assert_eq!(saved["active_path"], serde_json::to_value(&paths[active])?);
        Ok(())
    }

    fn saved_tabs(&self, paths: &[&PathBuf]) -> TestResult<Value> {
        let tabs = paths
            .iter()
            .map(|path| {
                let (_, pinned) = self
                    .pins
                    .iter()
                    .find(|(candidate, _)| candidate == *path)
                    .ok_or("expected pin record missing")?;
                Ok(serde_json::json!({"path":path, "pinned":pinned}))
            })
            .collect::<TestResult<Vec<_>>>()?;
        Ok(Value::Array(tabs))
    }
}

fn persistent_paths(paths: &[PathBuf]) -> Vec<&PathBuf> {
    paths
        .iter()
        .filter(|path| !path.to_string_lossy().starts_with("Katana://"))
        .collect()
}
