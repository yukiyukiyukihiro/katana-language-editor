use katana_ui_core::egui::text_command_surface::{
    TabStripControlPresentation, TabStripDropPolicy, TabStripGroupCapabilities,
    TabStripGroupDescriptor, TabStripGroupPopupPresentation, TabStripMenuEntry,
    TabStripMenuOperation, TabStripNavigationPresentation, TabStripProjection,
    TabStripRenamePolicy, TabStripSurfaceCapabilities, TabStripSwatchDescriptor, TabStripText,
};

use super::catalog::{RootRow, TabCatalog};

impl TabCatalog {
    pub(super) fn presentation(&self, revision: u64) -> TabStripProjection {
        let mut projection = TabStripProjection::new(revision, self.correlation.clone())
            .capabilities(self.surface_capabilities())
            .navigation(TabStripNavigationPresentation::new(
                TabStripControlPresentation::new(
                    TabStripText::new("Previous tab"),
                    TabStripText::new("Previous tab"),
                ),
                TabStripControlPresentation::new(
                    TabStripText::new("Next tab"),
                    TabStripText::new("Next tab"),
                ),
            ))
            .drop_policy(TabStripDropPolicy::NearestGhostCenter);

        for row in &self.order {
            projection = match *row {
                RootRow::Tab(index) => projection.tab(self.tab_descriptor(index)),
                RootRow::Group(index) => projection.group(self.group_descriptor(index)),
            };
        }

        projection
    }

    fn surface_capabilities(&self) -> TabStripSurfaceCapabilities {
        let navigation_enabled = self.document_count > 1;
        TabStripSurfaceCapabilities::new()
            .previous_available(navigation_enabled)
            .next_available(navigation_enabled)
            .restore_available(self.restore_offered)
            .tab_drop_at_end_available(self.drag_offered)
    }

    fn group_descriptor(&self, index: usize) -> TabStripGroupDescriptor {
        let group = &self.groups[index];
        let descriptor = TabStripGroupDescriptor::new(
            group.target.clone(),
            TabStripText::new(group.name.clone()),
        )
        .capabilities(self.group_capabilities(index))
        .popup(self.group_popup(index));
        let descriptor = self.add_group_swatches(descriptor, index);
        self.add_group_members(descriptor, index)
    }

    fn group_capabilities(&self, index: usize) -> TabStripGroupCapabilities {
        let group = &self.groups[index];
        TabStripGroupCapabilities::new()
            .collapsed(group.collapsed)
            .collapsible(true)
            .menu_available(group.name != "demo")
            .recolorable(true)
            .ungroupable(true)
            .renamable(group.rename_offered)
            .closeable(true)
    }

    fn group_popup(&self, index: usize) -> TabStripGroupPopupPresentation {
        let group = &self.groups[index];
        let popup = TabStripGroupPopupPresentation::new()
            .entry(TabStripMenuEntry::action(
                TabStripText::new("Ungroup"),
                TabStripText::new("Ungroup"),
                TabStripMenuOperation::Ungroup,
            ))
            .entry(TabStripMenuEntry::action(
                TabStripText::new("Close Group"),
                TabStripText::new("Close Group"),
                TabStripMenuOperation::CloseGroup,
            ));
        if group.rename_offered {
            popup
                .rename_placeholder(TabStripText::new("Group name"))
                .rename_policy(TabStripRenamePolicy::OnChange)
                .request_inline_rename(group.inline_rename_requested && group.name != "demo")
        } else {
            popup
        }
    }

    fn add_group_swatches(
        &self,
        mut descriptor: TabStripGroupDescriptor,
        index: usize,
    ) -> TabStripGroupDescriptor {
        for choice in &self.colors {
            descriptor = descriptor.swatch(
                TabStripSwatchDescriptor::new(choice.target.clone(), choice.color)
                    .selected(self.groups[index].color_hex == choice.hex)
                    .accessibility_label(TabStripText::new(choice.hex)),
            );
        }
        descriptor
    }

    fn add_group_members(
        &self,
        mut descriptor: TabStripGroupDescriptor,
        index: usize,
    ) -> TabStripGroupDescriptor {
        for &member in &self.groups[index].members {
            descriptor = descriptor.tab(self.tab_descriptor(member));
        }
        descriptor
    }
}
