use super::{TestResult, filesystem::read_json, fixture::Fixture, literals};
use crate::TextTabGroup;
use serde_json::{Value, json};
use std::path::PathBuf;

pub struct Expected {
    tabs: Vec<(PathBuf, bool)>,
    active: Option<usize>,
    active_path: Option<PathBuf>,
    groups: Vec<TextTabGroup>,
}

impl Expected {
    pub fn new(
        f: &Fixture,
        tabs: &[(&str, bool)],
        active: Option<usize>,
        active_name: Option<&str>,
        groups: Vec<TextTabGroup>,
    ) -> Self {
        Self {
            tabs: tabs.iter().map(|(name, pin)| (f.raw(name), *pin)).collect(),
            active,
            active_path: active_name.map(|name| f.raw(name)),
            groups,
        }
    }

    pub fn assert_memory(&self, f: &Fixture) {
        let snapshot = f.nav.registry.persistent_snapshot();
        let actual: Vec<_> = snapshot
            .documents
            .iter()
            .map(|d| (d.raw_path.clone(), d.pinned))
            .collect();
        assert_eq!(actual, self.tabs);
        assert_eq!(snapshot.raw_active_index, self.active);
        assert_eq!(f.nav.active_path(), self.active_path.as_deref());
        assert_eq!(f.groups.groups(), self.groups.as_slice());
    }

    pub fn assert_saved(&self, f: &Fixture) -> TestResult {
        self.assert_memory(f);
        assert_eq!(f.documents.settings(), self.settings());
        assert_eq!(f.documents.global(), global(true)?);
        let [settings, global_path, session] = f.destinations();
        assert_eq!(read_json(&settings)?, self.settings());
        assert_eq!(read_json(&global_path)?, global(true)?);
        assert_eq!(read_json(&session)?, self.session());
        assert_eq!(f.error, None);
        assert_preserved(f)
    }

    pub fn settings(&self) -> Value {
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .filter(|(p, _)| p.as_path() != std::path::Path::new("Katana://Demo/a.md"))
            .map(|(p, _)| p.display().to_string())
            .collect();
        json!({"version":"i3-full-caller", "workspace": {
            "last_workspace":"/keep", "open_tabs":tabs, "active_tab_idx":self.active,
            "ignored_directories":["keep"], "max_depth":7, "visible_extensions":["md"],
            "extensionless_excludes":["keep"], "restore_session":true,
            "open_workspace_in_tabs":false, "enable_drawio_mount":false,
            "future_workspace":{"nested":[null,{"s":"keep","n":17}],"empty":{}}
        }, "theme":{"palette":["keep",null]}, "editor":{"future":[false,[],{"keep":null}]},
            "extra":[{"key":"keep","value":"unchanged"}],
            "future_root":{"arr":[1,null,{"deep":[true,"keep"]}]}})
    }

    pub fn session(&self) -> Value {
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .filter(|(p, _)| p.as_path() != std::path::Path::new("Katana://Demo/a.md"))
            .map(|(p, pin)| json!({"path":p.display().to_string(),"pinned":pin}))
            .collect();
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
        json!({"version":2, "tabs":tabs,
            "active_path":self.active_path.as_ref().map(|p| p.display().to_string()),
            "expanded_directories":["x"], "groups":groups})
    }
}

pub(super) fn global(registered: bool) -> TestResult<Value> {
    let active = if registered { "a" } else { "/keep" };
    Ok(
        json!({"persisted":["/keep","a","a"],"histories":["/old","/keep"],
        "open_workspace_tabs":["a","/keep"],"active_workspace":active,
        "future_global":{"nested":[null,{"history":[false,"keep"]}],"empty":[]}}),
    )
}

pub(super) fn assert_preserved(f: &Fixture) -> TestResult {
    let old_settings = serde_json::from_str(literals::SETTINGS)?;
    assert_eq!(
        mask_settings(f.documents.settings()),
        mask_settings(old_settings)
    );
    let old_global = serde_json::from_str(literals::GLOBAL)?;
    assert_eq!(mask_global(f.documents.global()), mask_global(old_global));
    Ok(())
}

fn mask_settings(mut value: Value) -> Value {
    if let Some(workspace) = value.get_mut("workspace").and_then(Value::as_object_mut) {
        workspace.remove("open_tabs");
        workspace.remove("active_tab_idx");
    }
    value
}

fn mask_global(mut value: Value) -> Value {
    if let Some(global) = value.as_object_mut() {
        global.remove("active_workspace");
    }
    value
}
