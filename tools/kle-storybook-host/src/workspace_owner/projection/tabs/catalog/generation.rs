use super::TabCatalog;
use crate::HostError;
use katana_ui_core::egui::text_command_surface::{TabStripGroupTarget, TabStripTabTarget};

impl TabCatalog {
    pub(in crate::workspace_owner::projection::tabs) fn bind_generation(
        &mut self,
        generation: uuid::Uuid,
    ) -> Result<(), HostError> {
        let generation = generation.to_string();
        for (row_index, tab) in self.tabs.iter_mut().enumerate() {
            tab.target = TabStripTabTarget::from_opaque_bytes(Self::encode(&(
                "kle-tab-v3",
                &generation,
                tab.identity.to_string(),
                &tab.group,
                row_index,
            ))?);
        }
        for (group_index, group) in self.groups.iter_mut().enumerate() {
            group.target = TabStripGroupTarget::from_opaque_bytes(Self::encode(&(
                "kle-group-v3",
                &generation,
                &group.id,
                group_index,
            ))?);
        }
        Ok(())
    }
}
