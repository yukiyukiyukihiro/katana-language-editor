use super::TextTabGroups;
use crate::TextDocumentRegistry;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextReorderOutcome {
    MoveProcessed,
    SamePositionProcessed,
    DemoMoveSkipped,
    InvalidDifferentPositionSkipped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TextReorderError {
    #[error("invalid same-position reorder: from={from}, to={to}, len={len}")]
    InvalidSamePosition { from: usize, to: usize, len: usize },
}

impl TextTabGroups {
    pub fn reorder_document(
        &mut self,
        registry: &mut TextDocumentRegistry,
        from: usize,
        to: usize,
        new_group_id: Option<Option<String>>,
    ) -> Result<TextReorderOutcome, TextReorderError> {
        let len = registry.records.len();
        if from == to {
            if from >= len {
                return Err(TextReorderError::InvalidSamePosition { from, to, len });
            }
            self.reorder_same(registry, from, new_group_id);
            return Ok(TextReorderOutcome::SamePositionProcessed);
        }
        if from >= len || to > len {
            return Ok(TextReorderOutcome::InvalidDifferentPositionSkipped);
        }
        Ok(self.reorder_move(registry, from, to, new_group_id))
    }

    fn reorder_same(
        &mut self,
        registry: &mut TextDocumentRegistry,
        from: usize,
        intent: Option<Option<String>>,
    ) {
        let active = registry.active_path().map(Path::to_path_buf);
        let record = &registry.records[from];
        self.reorder_members(&record.raw_path, record.is_pinned, intent);
        restore_active_after_sort(registry, active.as_deref());
    }

    fn reorder_move(
        &mut self,
        registry: &mut TextDocumentRegistry,
        from: usize,
        to: usize,
        intent: Option<Option<String>>,
    ) -> TextReorderOutcome {
        let active = registry.active_path().map(Path::to_path_buf);
        let record = registry.records.remove(from);
        if record
            .raw_path
            .to_string_lossy()
            .starts_with("Katana://Demo/")
        {
            registry.records.insert(from, record);
            return TextReorderOutcome::DemoMoveSkipped;
        }
        self.reorder_members(&record.raw_path, record.is_pinned, intent);
        registry
            .records
            .insert(if to > from { to - 1 } else { to }, record);
        restore_active_after_sort(registry, active.as_deref());
        TextReorderOutcome::MoveProcessed
    }

    fn reorder_members(&mut self, path: &Path, pinned: bool, intent: Option<Option<String>>) {
        let Some(target) = intent else { return };
        let raw = path.to_string_lossy();
        for group in &mut self.groups {
            group.members.retain(|member| member != raw.as_ref());
        }
        if !pinned
            && !raw.starts_with("Katana://")
            && let Some(id) = target
            && let Some(group) = self
                .groups
                .iter_mut()
                .find(|group| group.id == id && !group.is_demo())
        {
            group.members.push(raw.into_owned());
        }
    }
}

fn restore_active_after_sort(registry: &mut TextDocumentRegistry, active: Option<&Path>) {
    /* WHY: 移動前のPathを使い、同値Pathが複数ある場合も原典どおりFIRSTを選ぶ。 */
    registry.records.sort_by_key(|record| !record.is_pinned);
    if let Some(path) = active
        && let Some(index) = registry
            .records
            .iter()
            .position(|record| record.raw_path == path)
    {
        registry.active = Some(index);
    }
}
