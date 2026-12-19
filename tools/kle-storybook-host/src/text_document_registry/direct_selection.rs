use super::{Record, RecordContent, TextDocumentRegistry};
use crate::{FunctionalEditorHost, HostError};
use std::path::Path;

#[path = "direct_selection/types.rs"]
mod types;
pub(crate) use types::{
    RegisteredContent, RegisteredDocument, RegisteredSlotError, RequestedMaterializeError,
};

impl TextDocumentRegistry {
    pub(crate) fn load_registered_candidate(
        &self,
        requested: &Path,
        read_only: bool,
    ) -> Result<FunctionalEditorHost, HostError> {
        self.host_factory.load(requested, read_only)
    }

    pub(crate) fn install_registered_candidate(
        &mut self,
        slot: usize,
        requested: &Path,
        identity: uuid::Uuid,
        host: FunctionalEditorHost,
    ) -> bool {
        let Ok(record) = self.requested_record(slot, requested) else {
            return false;
        };
        if record.identity != identity || !matches!(record.content, RecordContent::Unloaded) {
            return false;
        }
        record.set_content(RecordContent::Text(host));
        true
    }

    pub(crate) fn first_registered(&self, path: &Path) -> Option<RegisteredDocument> {
        let (slot, record) = self
            .records
            .iter()
            .enumerate()
            .find(|(_slot, record)| record.raw_path == path)?;
        let content = match &record.content {
            RecordContent::Unloaded => RegisteredContent::Unloaded,
            RecordContent::Text(_host) => RegisteredContent::Text,
        };
        Some(RegisteredDocument { slot, content })
    }

    pub(crate) fn select_registered_slot(
        &mut self,
        slot: usize,
    ) -> Result<(), RegisteredSlotError> {
        if self.records.get(slot).is_none() {
            return Err(RegisteredSlotError {
                slot,
                len: self.records.len(),
            });
        }
        self.active = Some(slot);
        Ok(())
    }

    pub(crate) fn materialize_requested_text(
        &mut self,
        slot: usize,
        requested: &Path,
        read_only: bool,
    ) -> Result<(), RequestedMaterializeError> {
        let factory = self.host_factory;
        let record = self.requested_record(slot, requested)?;
        match &record.content {
            RecordContent::Text(_host) => return Ok(()),
            RecordContent::Unloaded => (),
        }
        let host = factory.load(requested, read_only)?;
        record.raw_path = requested.to_owned();
        record.set_content(RecordContent::Text(host));
        Ok(())
    }

    fn requested_record(
        &mut self,
        slot: usize,
        requested: &Path,
    ) -> Result<&mut Record, RequestedMaterializeError> {
        let len = self.records.len();
        let record = self
            .records
            .get_mut(slot)
            .ok_or(RegisteredSlotError { slot, len })?;
        if record.raw_path != requested {
            return Err(RequestedMaterializeError::PathMismatch {
                slot,
                registered: record.raw_path.clone(),
                requested: requested.to_owned(),
            });
        }
        Ok(record)
    }
}

#[cfg(test)]
#[path = "direct_selection/fixture.rs"]
pub(crate) mod fixture;
#[cfg(test)]
#[path = "direct_selection/tests.rs"]
mod tests;
