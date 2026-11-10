use super::{
    AppGroupStore, CallerOwnedDocuments, SaveStage, WorkspaceSaveInput, WorkspaceSaveReport,
    filesystem, projection,
};
use crate::TextTabGroups;
use crate::text_document_registry::RegistryPersistentSnapshot;
use std::path::Path;

impl AppGroupStore {
    pub(super) fn save_settings(
        &self,
        documents: &CallerOwnedDocuments,
        error: &mut Option<String>,
        report: &mut WorkspaceSaveReport,
    ) {
        let serialized = report.attempt(SaveStage::SettingsSerialize, || {
            serde_json::to_string_pretty(&documents.settings).map_err(Into::into)
        });
        let saved = match serialized {
            Some(json) => write_settings(&self.settings_path, &json, report),
            None => {
                report.skip_remaining(&[SaveStage::SettingsPrepareDir, SaveStage::SettingsWrite]);
                None
            }
        };
        *error = if saved.is_some() {
            None
        } else {
            report.last_failure()
        };
    }

    pub(super) fn save_global(
        &self,
        documents: &mut CallerOwnedDocuments,
        root: &Path,
        report: &mut WorkspaceSaveReport,
    ) {
        if !documents.activate_registered_workspace(&root.display().to_string()) {
            report.skip(
                SaveStage::GlobalDecision,
                super::SaveSkip::UnregisteredWorkspace,
            );
            return;
        }
        report.success(SaveStage::GlobalDecision);
        self.write_global(documents, report);
    }

    pub(super) fn write_global(
        &self,
        documents: &CallerOwnedDocuments,
        report: &mut WorkspaceSaveReport,
    ) {
        if report
            .attempt(SaveStage::GlobalPrepareDir, || {
                filesystem::prepare(&self.global_path, true)
            })
            .is_none()
        {
            report.skip_remaining(&[SaveStage::GlobalSerialize, SaveStage::GlobalWrite]);
            return;
        }
        let serialized = report.attempt(SaveStage::GlobalSerialize, || {
            serde_json::to_string_pretty(&documents.global).map_err(Into::into)
        });
        if let Some(json) = serialized {
            let _ = report.attempt(SaveStage::GlobalWrite, || {
                filesystem::write(&self.global_path, &json)
            });
        } else {
            report.skip_remaining(&[SaveStage::GlobalWrite]);
        }
    }

    pub(super) fn save_session(
        &self,
        snapshot: &RegistryPersistentSnapshot,
        groups: &TextTabGroups,
        workspace: &WorkspaceSaveInput,
        root: &Path,
        report: &mut WorkspaceSaveReport,
    ) {
        let serialized = report.attempt(SaveStage::V2Serialize, || {
            serde_json::to_string(&projection::session(snapshot, groups, workspace))
                .map_err(Into::into)
        });
        if let Some(json) = serialized {
            self.write_session(root, &json, report);
        } else {
            /* WHY: 固定wireの通常入力では非到達だが、失敗時に実writeへ進めない。 */
            report.skip_remaining(&[SaveStage::V2PrepareDir, SaveStage::V2Write]);
        }
    }

    pub(super) fn write_session(&self, root: &Path, json: &str, report: &mut WorkspaceSaveReport) {
        let prepared = report.attempt(SaveStage::V2PrepareDir, || {
            let path =
                self.workspace_state_path(root)
                    .map_err(|source| super::SaveFailure::Io {
                        path: self.settings_path.clone(),
                        source,
                    })?;
            filesystem::prepare(&path, false)?;
            Ok(path)
        });
        if let Some(path) = prepared {
            let _ = report.attempt(SaveStage::V2Write, || filesystem::write(&path, json));
        } else {
            report.skip_remaining(&[SaveStage::V2Write]);
        }
    }
}

fn write_settings(path: &Path, json: &str, report: &mut WorkspaceSaveReport) -> Option<()> {
    if report
        .attempt(SaveStage::SettingsPrepareDir, || {
            filesystem::prepare(path, false)
        })
        .is_none()
    {
        report.skip_remaining(&[SaveStage::SettingsWrite]);
        return None;
    }
    report.attempt(SaveStage::SettingsWrite, || filesystem::write(path, json))
}
