use super::{Record, TextDocumentRegistry};

impl TextDocumentRegistry {
    pub fn close_other_text(&mut self, index: usize) {
        if index >= self.records.len() {
            return;
        }
        let target = self.records[index].raw_path.clone();
        let mut keep = Vec::new();
        let mut active = None;
        for record in std::mem::take(&mut self.records) {
            if record.raw_path == target {
                active = Some(keep.len());
                keep.push(record);
            } else if record.is_pinned {
                keep.push(record);
            } else {
                self.push_recently_closed(record.raw_path, record.is_pinned);
            }
        }
        self.records = keep;
        if let Some(active) = active {
            self.active = Some(active);
        }
    }

    pub fn close_all_text(&mut self) {
        self.retain_bulk_text(|_, record| record.is_pinned);
        if self.records.is_empty() {
            self.active = None;
        } else if self.active.is_some() {
            self.active = Some(0);
        }
    }

    pub fn close_right_text(&mut self, index: usize) {
        let active_path = self.active_path().map(std::path::Path::to_path_buf);
        self.retain_bulk_text(|position, record| position <= index || record.is_pinned);
        if let Some(path) = active_path {
            self.active = self
                .records
                .iter()
                .position(|record| record.raw_path == path)
                .or(Some(index.min(self.records.len().saturating_sub(1))));
        }
    }

    pub fn close_left_text(&mut self, index: usize) {
        let active_path = self.active_path().map(std::path::Path::to_path_buf);
        self.retain_bulk_text(|position, record| position >= index || record.is_pinned);
        if let Some(path) = active_path {
            self.active = self
                .records
                .iter()
                .position(|record| record.raw_path == path)
                .or(Some(0));
        }
    }

    fn retain_bulk_text(&mut self, keep: impl Fn(usize, &Record) -> bool) {
        let mut retained = Vec::new();
        for (index, record) in std::mem::take(&mut self.records).into_iter().enumerate() {
            if keep(index, &record) {
                retained.push(record);
            } else {
                self.push_recently_closed(record.raw_path, record.is_pinned);
            }
        }
        self.records = retained;
    }
}
