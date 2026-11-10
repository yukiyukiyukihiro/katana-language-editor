use super::literals;
use super::support::{Fixture, TestResult};
use crate::TextTabGroup;
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

pub struct Expected {
    pub tabs: Vec<(PathBuf, bool)>,
    pub active: Option<usize>,
    pub groups: Vec<TextTabGroup>,
}

impl Expected {
    pub fn new(
        f: &Fixture,
        tabs: &[(&str, bool)],
        active: Option<usize>,
        groups: Vec<TextTabGroup>,
    ) -> Self {
        Self {
            tabs: tabs
                .iter()
                .map(|(name, pin)| (f.path(name), *pin))
                .collect(),
            active,
            groups,
        }
    }

    pub fn assert_all(&self, f: &Fixture) -> TestResult {
        self.assert_memory(f);
        self.assert_documents(f, true)?;
        assert_eq!(read(&f.path("settings/settings.json"))?, self.settings());
        assert_eq!(read(&f.global_file)?, global(true)?);
        assert_eq!(read(&f.session_path())?, self.session());
        assert_eq!(f.error, None);
        Ok(())
    }

    pub fn assert_memory(&self, f: &Fixture) {
        let snapshot = f.nav.registry.persistent_snapshot();
        let actual: Vec<_> = snapshot
            .documents
            .iter()
            .map(|doc| (doc.raw_path.clone(), doc.pinned))
            .collect();
        assert_eq!(actual, self.tabs);
        assert_eq!(snapshot.raw_active_index, self.active);
        assert_eq!(f.groups.groups(), self.groups.as_slice());
    }

    pub fn assert_documents(&self, f: &Fixture, registered: bool) -> TestResult {
        assert_eq!(f.documents.settings(), self.settings());
        assert_eq!(f.documents.global(), global(registered)?);
        let before = serde_json::from_str(literals::SETTINGS)?;
        assert_eq!(mask_settings(f.documents.settings()), mask_settings(before));
        let before = serde_json::from_str(literals::GLOBAL)?;
        assert_eq!(mask_global(f.documents.global()), mask_global(before));
        Ok(())
    }

    pub fn settings(&self) -> Value {
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .map(|(p, _)| p.display().to_string())
            .collect();
        json!({
            "version":"fixture-owned", "workspace": {
                "last_workspace":"/keep", "open_tabs":tabs, "active_tab_idx":self.active,
                "ignored_directories":["keep"], "max_depth":7, "visible_extensions":["md"],
                "extensionless_excludes":["keep"], "restore_session":true,
                "open_workspace_in_tabs":false, "enable_drawio_mount":false,
                "future_workspace":{"nested":[null,{"s":"keep","n":17}],"empty":{}}
            },
            "theme":{"future_theme":{"palette":["keep",null]}},
            "editor":{"future_editor":[false,[],{"keep":null}]},
            "extra":[{"key":"keep","value":"unchanged"}],
            "future_root":{"arr":[1,null,{"deep":[true,"keep"]}]}
        })
    }

    pub fn session(&self) -> Value {
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .map(|(p, pin)| json!({"path":p.display().to_string(),"pinned":pin}))
            .collect();
        let active = self
            .active
            .and_then(|i| self.tabs.get(i))
            .map(|(p, _)| p.display().to_string());
        let groups: Vec<_> = self
            .groups
            .iter()
            .map(|g| {
                json!({
                    "id":g.id,"name":g.name,"color_hex":g.color_hex,
                    "collapsed":g.collapsed,"members":g.members,
                })
            })
            .collect();
        json!({"version":2,"tabs":tabs,"active_path":active,
            "expanded_directories":["x"],"groups":groups})
    }
}

pub(super) fn read(path: &std::path::Path) -> TestResult<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

pub(super) fn global(registered: bool) -> TestResult<Value> {
    Ok(serde_json::from_str(if registered {
        literals::GLOBAL_AFTER
    } else {
        literals::GLOBAL
    })?)
}

fn mask_settings(mut value: Value) -> Value {
    if let Some(workspace) = value.get_mut("workspace").and_then(Value::as_object_mut) {
        workspace.remove("open_tabs");
        workspace.remove("active_tab_idx");
    }
    value
}

fn mask_global(mut value: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.remove("active_workspace");
    }
    value
}
