use crate::{
    HostError, ImageAssetPlan, ImageAssetSettings,
    host::State,
    image_asset_io::{ImageAssetError, ImageAssetWriter},
    image_clipboard::ClipboardImagePayload,
};
use katana_language_editor::markdown::MarkdownEditor;
use std::{path::PathBuf, sync::Arc};

mod file_picker;

#[derive(Clone, Default)]
pub(crate) struct ImageIngestState {
    pub(crate) settings: ImageAssetSettings,
    pub(crate) workspace_settings: Option<serde_json::Value>,
    native_file_picker: bool,
    pending: Option<PendingImage>,
}

#[derive(Clone)]
pub(crate) struct PendingImage {
    plan: ImageAssetPlan,
    bytes: Arc<[u8]>,
    document: PathBuf,
    source_revision: u64,
    inserted_revision: u64,
    projection: u64,
}

impl ImageIngestState {
    pub(crate) fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    pub(crate) fn take_pending(&mut self) -> Option<PendingImage> {
        self.pending.take()
    }

    fn resolved_settings(&self) -> Result<ImageAssetSettings, ImageAssetError> {
        match &self.workspace_settings {
            Some(settings) => ImageAssetSettings::from_workspace(settings),
            None => Ok(self.settings.clone()),
        }
    }
}

impl PendingImage {
    pub(crate) fn publish(self) -> Result<(), ImageAssetError> {
        ImageAssetWriter::publish(&self.plan, &self.bytes, &self.document)
    }
}

impl State {
    pub(crate) fn prepare_image(
        &mut self,
        payload: ClipboardImagePayload,
    ) -> Result<(), HostError> {
        if self.image_ingest.has_pending() {
            return Err(ImageAssetError::ConflictingBatch.into());
        }
        if self.snapshot.is_read_only() {
            return Err(katana_language_editor::editing::EditingError::ReadOnly.into());
        }
        let document = self
            .storage
            .document_path()
            .ok_or(ImageAssetError::UnsavedDocument)?
            .to_owned();
        let settings = self.image_ingest.resolved_settings()?;
        let asset_id = uuid::Uuid::new_v4().to_string();
        let plan = settings.plan_payload(&document, payload.extension, &asset_id);
        self.insert_pending_image(plan, document, payload.bytes)
    }

    fn insert_pending_image(
        &mut self,
        plan: ImageAssetPlan,
        document: PathBuf,
        bytes: Arc<[u8]>,
    ) -> Result<(), HostError> {
        let source_revision = self.snapshot.revision();
        let transaction = MarkdownEditor::insert_image(&self.snapshot, plan.markdown_path())?;
        self.apply_transaction(transaction)?;
        self.image_ingest.pending = Some(PendingImage {
            plan,
            bytes,
            document,
            source_revision,
            inserted_revision: self.snapshot.revision(),
            projection: self.latest_projection_revision,
        });
        Ok(())
    }

    pub(crate) fn validate_image_batch(&self, current: &Self) -> Result<(), HostError> {
        let Some(pending) = &self.image_ingest.pending else {
            return Ok(());
        };
        if current.snapshot.revision() != pending.source_revision
            || current.latest_projection_revision != pending.projection
            || self.latest_projection_revision != pending.projection
            || current.storage.document_path() != Some(pending.document.as_path())
            || self.storage.document_path() != Some(pending.document.as_path())
            || self.snapshot.revision() != pending.inserted_revision
            || current.snapshot.is_read_only()
            || self.snapshot.is_read_only()
        {
            return Err(ImageAssetError::ConflictingBatch.into());
        }
        Ok(())
    }
}
