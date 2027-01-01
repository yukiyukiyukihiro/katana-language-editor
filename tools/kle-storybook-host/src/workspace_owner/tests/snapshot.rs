use super::{TestResult, capture::HostCapture, fixture::Fixture};
use crate::WorkspaceAppOwner;
use crate::WorkspaceCloseRequestError;
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(in crate::workspace_owner) struct OwnerSnapshot {
    visible: Value,
    pending_close: Option<crate::WorkspaceCloseRequest>,
    pending_popup_action: Option<crate::GroupLifecycleAction>,
    pending_tab_selection: Option<PathBuf>,
    pending_tab_pin: Option<usize>,
    pending_tab_pin_identity: Option<uuid::Uuid>,
    pending_tab_close_identity: Option<uuid::Uuid>,
    pending_tab_bulk_close: Option<(crate::WorkspaceBulkClose, Option<uuid::Uuid>)>,
    pending_tab_restore: bool,
    pending_tab_group_creation: Option<PathBuf>,
    pending_tab_group_add: Option<(String, PathBuf)>,
    pending_tab_group_removal: Option<PathBuf>,
    hosts: Vec<(PathBuf, HostCapture)>,
    disk: Vec<(PathBuf, Vec<u8>)>,
}

impl OwnerSnapshot {
    pub fn capture(f: &Fixture) -> TestResult<Self> {
        let layout = Records::capture(f.owner.coordinator.registry_for_owner());
        let hosts = layout
            .slots
            .iter()
            .filter_map(|s| match &s.payload {
                Payload::Text(host) => Some((s.path.clone(), HostCapture::new(host))),
                Payload::Unloaded => None,
            })
            .collect();
        Ok(Self {
            visible: visible(&f.owner)?,
            pending_close: f.owner.pending_close_request(),
            pending_popup_action: f.owner.pending_group_popup_action().cloned(),
            pending_tab_pin: f.owner.pending_tab_pin(),
            pending_tab_pin_identity: f.owner.pending_tab_pin_identity(),
            pending_tab_close_identity: f.owner.pending_tab_close_identity(),
            pending_tab_bulk_close: f.owner.pending_tab_bulk_close(),
            pending_tab_restore: f.owner.pending_tab_restore(),
            pending_tab_group_creation: f.owner.pending_tab_group_creation().map(Path::to_path_buf),
            pending_tab_group_add: pending_group_add(&f.owner),
            pending_tab_group_removal: f.owner.pending_tab_group_removal().map(Path::to_path_buf),
            pending_tab_selection: f.owner.pending_tab_selection().map(Path::to_path_buf),
            hosts,
            disk: f.disk()?,
        })
    }

    pub fn unchanged(&self, f: &Fixture) -> TestResult {
        self.unchanged_with_pending_close(f, self.pending_close)
    }

    pub fn unchanged_with_pending_close(
        &self,
        f: &Fixture,
        expected_pending_close: Option<crate::WorkspaceCloseRequest>,
    ) -> TestResult {
        assert_eq!(visible(&f.owner)?, self.visible);
        self.assert_pending(&f.owner, expected_pending_close);
        assert_eq!(f.disk()?, self.disk);
        let layout = Records::capture(f.owner.coordinator.registry_for_owner());
        for (path, captured) in &self.hosts {
            captured.unchanged()?;
            let slot = layout
                .slots
                .iter()
                .find(|s| &s.path == path)
                .ok_or("snapshot host missing")?;
            match &slot.payload {
                Payload::Text(host) => captured.same_host(host)?,
                Payload::Unloaded => return Err("snapshot host unloaded".into()),
            }
        }
        Ok(())
    }

    pub fn assert_fresh_pending_close_request(
        &self,
        f: &mut Fixture,
    ) -> TestResult<crate::WorkspaceCloseRequest> {
        let old = self.pending_close.ok_or("prepared close request missing")?;
        let new = f
            .owner
            .pending_close_request()
            .ok_or("fresh close request missing")?;
        assert_ne!(old, new);
        assert_eq!(old.record_identity(), new.record_identity());
        assert_request_mismatch(f.owner.confirm_close_request(old)?)?;
        self.unchanged_with_pending_close(f, Some(new))?;
        assert_request_mismatch(f.owner.cancel_close_request(old)?)?;
        self.unchanged_with_pending_close(f, Some(new))?;
        Ok(new)
    }

    fn assert_pending(
        &self,
        owner: &WorkspaceAppOwner,
        expected_pending_close: Option<crate::WorkspaceCloseRequest>,
    ) {
        self.assert_pending_groups(owner);
        assert_eq!(owner.pending_close_request(), expected_pending_close);
        assert_eq!(owner.pending_tab_pin(), self.pending_tab_pin);
        assert_eq!(owner.pending_tab_restore(), self.pending_tab_restore);
        assert_eq!(owner.pending_tab_bulk_close(), self.pending_tab_bulk_close);
        assert_eq!(
            owner.pending_tab_close_identity(),
            self.pending_tab_close_identity
        );
        assert_eq!(
            owner.pending_tab_pin_identity(),
            self.pending_tab_pin_identity
        );
        assert_eq!(
            owner.pending_tab_selection(),
            self.pending_tab_selection.as_deref()
        );
    }

    fn assert_pending_groups(&self, owner: &WorkspaceAppOwner) {
        assert_eq!(
            owner.pending_group_popup_action(),
            self.pending_popup_action.as_ref()
        );
        assert_eq!(
            owner.pending_tab_group_creation(),
            self.pending_tab_group_creation.as_deref()
        );
        assert_eq!(pending_group_add(owner), self.pending_tab_group_add);
        assert_eq!(
            owner.pending_tab_group_removal(),
            self.pending_tab_group_removal.as_deref()
        );
    }
}

fn assert_request_mismatch<T>(
    operation: crate::WorkspaceOperation<Result<T, WorkspaceCloseRequestError>>,
) -> TestResult {
    assert!(matches!(
        operation.outcome,
        Err(WorkspaceCloseRequestError::RequestMismatch)
    ));
    operation.binding_epoch?;
    Ok(())
}

fn pending_group_add(owner: &WorkspaceAppOwner) -> Option<(String, PathBuf)> {
    owner
        .pending_tab_group_add()
        .map(|(group, path)| (group.to_owned(), path.to_owned()))
}

fn visible(owner: &WorkspaceAppOwner) -> TestResult<Value> {
    let v = owner.view();
    let layout = Records::capture(owner.coordinator.registry_for_owner());
    let mut expanded: Vec<_> = v.workspace.expanded_directories.iter().collect();
    expanded.sort();
    Ok(json!({
        "active":format!("{:?}", v.active), "raw":v.raw_active_index,
        "documents":format!("{:?}", v.documents), "groups":v.groups.groups(),
        "recent":layout.recent, "pending":v.pending,
        "pending_close":v.pending_close_confirm, "pending_close_raw_index":v.pending_close_raw_index, "settings":v.settings.settings(),
        "pending_inline_rename":owner.pending_inline_rename_group(),
        "global":v.settings.global(), "error":v.settings_save_error,
        "root":v.workspace.root, "temporary":v.workspace.temporary, "expanded":expanded,
        "mode":format!("{:?}", v.view_mode), "modal":v.search_modal_open,
        "scroll":v.scroll_to_line, "epoch":format!("{:?}", v.binding_epoch),
        "policy_read_only":owner.context.policy.read_only
        ,"store":format!("{:?}", owner.context.store)
        ,"all_view_modes":format!("{:?}", owner.coordinator.owner_test_view_modes())
        ,"projection_revision":owner.projection.revision
    }))
}
