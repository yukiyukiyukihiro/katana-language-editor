use super::{Record, RecordContent, TextDocumentRegistry, text_host_factory::TextHostFactory};
use crate::HostError;
use std::path::Path;

impl Record {
    pub(super) fn materialize(
        &mut self,
        read_only: bool,
        factory: TextHostFactory,
    ) -> Result<(), HostError> {
        if matches!(&self.content, RecordContent::Unloaded) {
            let host = factory.load(&self.raw_path, read_only)?;
            self.set_content(RecordContent::Text(host));
        }
        Ok(())
    }
}

impl TextDocumentRegistry {
    pub(crate) fn append_unloaded(&mut self, path: &Path) -> usize {
        if let Some(index) = self
            .records
            .iter()
            .position(|record| record.raw_path == path)
        {
            return index;
        }
        let index = self.records.len();
        self.records
            .push(Record::new(path.to_owned(), RecordContent::Unloaded, false));
        index
    }
}
