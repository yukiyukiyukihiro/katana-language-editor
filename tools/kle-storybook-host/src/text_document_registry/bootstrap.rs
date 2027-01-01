use super::{Record, RecordContent, TextDocumentRegistry};
use crate::HostError;
use std::path::Path;

impl TextDocumentRegistry {
    pub(crate) fn bootstrap_push(
        &mut self,
        path: &Path,
        pinned: bool,
        load: bool,
        read_only: bool,
    ) -> Result<(), HostError> {
        let content = if load {
            RecordContent::Text(self.host_factory.load(path, read_only)?)
        } else {
            RecordContent::Unloaded
        };
        /* WHY: 起動時だけ重複とpin順を保存し、通常操作のdedup/sort/SAVEを通さない。 */
        self.records.push(Record::new(path.into(), content, pinned));
        Ok(())
    }

    pub(crate) fn bootstrap_active(&mut self, raw: Option<usize>) -> Option<usize> {
        /* WHY: 起動後の件数への二段目clampであり、運用raw indexには適用しない。 */
        self.active = if self.records.is_empty() {
            None
        } else {
            Some(raw.unwrap_or(0).min(self.records.len() - 1))
        };
        self.active
    }
}
