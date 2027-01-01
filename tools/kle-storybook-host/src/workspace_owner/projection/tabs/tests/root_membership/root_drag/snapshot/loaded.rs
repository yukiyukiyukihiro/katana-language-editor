use super::{Scenario, TestResult};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{DocumentState, FunctionalEditorHost};
use std::{path::PathBuf, rc::Rc};

pub(super) struct LoadedHosts {
    entries: Vec<LoadedHost>,
}

struct LoadedHost {
    path: PathBuf,
    host: FunctionalEditorHost,
    expected: DocumentState,
}

impl LoadedHosts {
    pub(super) fn capture(scenario: &Scenario) -> Self {
        let owner = scenario.owner.borrow();
        let layout = Records::capture(owner.coordinator.registry_for_owner());
        let entries = layout
            .slots
            .into_iter()
            .filter_map(|slot| {
                let Payload::Text(host) = slot.payload else {
                    return None;
                };
                Some(LoadedHost {
                    path: slot.path,
                    expected: host.state(),
                    host,
                })
            })
            .collect();
        Self { entries }
    }

    pub(super) fn unchanged(&self, scenario: &Scenario) -> TestResult {
        let owner = scenario.owner.borrow();
        let layout = Records::capture(owner.coordinator.registry_for_owner());
        let loaded_count = layout
            .slots
            .iter()
            .filter(|slot| matches!(&slot.payload, Payload::Text(_)))
            .count();
        assert_eq!(loaded_count, self.entries.len());
        for entry in &self.entries {
            let slot = layout
                .slots
                .iter()
                .find(|slot| slot.path == entry.path)
                .ok_or("loaded host path missing")?;
            let Payload::Text(host) = &slot.payload else {
                return Err("loaded host became unloaded".into());
            };
            entry.unchanged(host);
        }
        Ok(())
    }
}

impl LoadedHost {
    fn unchanged(&self, host: &FunctionalEditorHost) {
        assert!(Rc::ptr_eq(&self.host.shared(), &host.shared()));
        let actual = host.state();
        assert_eq!(actual.text, self.expected.text);
        assert_eq!(actual.revision, self.expected.revision);
        assert_eq!(actual.dirty, self.expected.dirty);
        assert_eq!(actual.read_only, self.expected.read_only);
        assert_eq!(actual.undo_len, self.expected.undo_len);
        assert_eq!(actual.redo_len, self.expected.redo_len);
    }
}
