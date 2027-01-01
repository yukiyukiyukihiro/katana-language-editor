use super::catalog::TabCatalog;
use katana_ui_core::egui::text_command_surface::{
    TabStripContextMenuPresentation, TabStripControlPresentation, TabStripMenuEntry,
    TabStripMenuOperation, TabStripTabCapabilities, TabStripTabDescriptor, TabStripText,
};

impl TabCatalog {
    pub(super) fn tab_descriptor(&self, index: usize) -> TabStripTabDescriptor {
        let descriptor = self.tab_control(index);
        descriptor.context_menu(self.tab_menu(index))
    }

    fn tab_control(&self, index: usize) -> TabStripTabDescriptor {
        let tab = &self.tabs[index];
        let path = tab.path.display().to_string();
        TabStripTabDescriptor::new(tab.target.clone(), TabStripText::new(tab.label.clone()))
            .tooltip(TabStripText::new(path))
            .capabilities(
                TabStripTabCapabilities::new()
                    .active(tab.active)
                    .dirty(tab.dirty)
                    .pinned(tab.pinned)
                    .draggable(self.drag_offered && tab.drag_source_allowed())
                    .groupable(tab.groupable())
                    .selectable(!tab.active)
                    .closeable(true),
            )
            .trailing_control(TabStripControlPresentation::new(
                TabStripText::new(if tab.pinned { "Unpin" } else { "Close" }),
                TabStripText::new(if tab.pinned { "Unpin" } else { "Close" }),
            ))
    }

    fn tab_menu(&self, index: usize) -> TabStripContextMenuPresentation {
        let tab = &self.tabs[index];
        let mut menu = self.base_tab_menu();
        if !tab.virtual_path {
            menu = self.add_membership_entries(menu, index);
        }
        if self.restore_offered && !tab.virtual_path {
            menu = menu
                .entry(TabStripMenuEntry::separator())
                .entry(TabStripMenuEntry::action(
                    TabStripText::new("Restore Closed Tab"),
                    TabStripText::new("Restore Closed Tab"),
                    TabStripMenuOperation::RestoreClosed,
                ));
        }
        menu
    }

    fn base_tab_menu(&self) -> TabStripContextMenuPresentation {
        let mut menu = TabStripContextMenuPresentation::new();
        for (label, operation) in [
            ("Close", TabStripMenuOperation::RequestClose),
            ("Close Others", TabStripMenuOperation::CloseOthers),
            ("Close All", TabStripMenuOperation::CloseAll),
            ("Close Tabs to Right", TabStripMenuOperation::CloseToRight),
            ("Close Tabs to Left", TabStripMenuOperation::CloseToLeft),
        ] {
            menu = menu.entry(TabStripMenuEntry::action(
                TabStripText::new(label),
                TabStripText::new(label),
                operation,
            ));
        }
        menu
    }

    fn add_membership_entries(
        &self,
        mut menu: TabStripContextMenuPresentation,
        index: usize,
    ) -> TabStripContextMenuPresentation {
        let tab = &self.tabs[index];
        menu = menu
            .entry(TabStripMenuEntry::separator())
            .entry(TabStripMenuEntry::action(
                TabStripText::new(if tab.pinned { "Unpin" } else { "Pin" }),
                TabStripText::new(if tab.pinned { "Unpin" } else { "Pin" }),
                TabStripMenuOperation::SetPinned(!tab.pinned),
            ));
        if tab.groupable() {
            self.membership_menu(menu, index)
        } else {
            menu
        }
    }

    fn membership_menu(
        &self,
        mut menu: TabStripContextMenuPresentation,
        index: usize,
    ) -> TabStripContextMenuPresentation {
        let grouped = self.tab_is_grouped(index);
        if grouped {
            menu = menu.entry(TabStripMenuEntry::action(
                TabStripText::new("Remove from Group"),
                TabStripText::new("Remove from Group"),
                TabStripMenuOperation::RemoveFromGroup,
            ));
        }
        let has_non_demo_group = self.groups.iter().any(|group| group.id != "demo");
        if !has_non_demo_group && !grouped {
            return menu.entry(Self::create_group_action());
        }
        menu.entry(self.add_group_submenu(index))
    }

    fn tab_is_grouped(&self, index: usize) -> bool {
        self.groups
            .iter()
            .any(|group| group.contains(&self.tabs[index].path))
    }

    fn add_group_submenu(&self, index: usize) -> TabStripMenuEntry {
        let groups = self
            .groups
            .iter()
            .filter(|group| group.accepts(&self.tabs[index]));
        let has_candidates = groups.clone().next().is_some();
        let mut submenu = TabStripMenuEntry::submenu(
            TabStripText::new("Add to Group"),
            TabStripText::new("Add to Group"),
        )
        .child(Self::create_group_action());
        if has_candidates {
            submenu = submenu.child(TabStripMenuEntry::separator());
        }
        for group in groups {
            submenu = submenu.child(TabStripMenuEntry::action(
                TabStripText::new(group.name.clone()),
                TabStripText::new(group.name.clone()),
                TabStripMenuOperation::MoveToGroup(group.target.clone()),
            ));
        }
        submenu
    }

    fn create_group_action() -> TabStripMenuEntry {
        TabStripMenuEntry::action(
            TabStripText::new("Create New Group"),
            TabStripText::new("Create New Group"),
            TabStripMenuOperation::CreateGroup,
        )
    }
}
