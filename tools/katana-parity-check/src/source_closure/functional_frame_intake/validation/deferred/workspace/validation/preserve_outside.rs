use super::{Snapshot, same_expanded};

impl Snapshot {
    pub(super) fn validate_preserve_outside_snapshot(
        &self,
        after: &Self,
        active_path: &str,
    ) -> Result<(), String> {
        if self.version != 2
            || after.version != self.version
            || self.tabs != after.tabs
            || !same_expanded(&self.expanded_directories, &after.expanded_directories)
            || self.active_path.as_deref() != Some(active_path)
            || after.active_path.as_deref() != Some(active_path)
        {
            return Err(
                "deferred tab workspace persistence does not preserve the outside active document"
                    .into(),
            );
        }
        Ok(())
    }
}
