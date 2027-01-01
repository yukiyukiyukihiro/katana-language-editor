mod preserve_outside;

use super::{Group, Snapshot, Tab, same_expanded};

impl Snapshot {
    pub(in crate::source_closure::functional_frame_intake::validation::deferred) fn validate_collapse(
        mut self,
        after: Self,
        group_id: &str,
        (before_path, after_path): (&str, &str),
    ) -> Result<(), String> {
        if self.version != 2
            || after.version != self.version
            || self.tabs != after.tabs
            || !same_expanded(&self.expanded_directories, &after.expanded_directories)
            || self.active_path.as_deref() != Some(before_path)
            || after.active_path.as_deref() != Some(after_path)
        {
            return Err("deferred tab workspace persistence does not match the frames".into());
        }
        let mut matching = self.groups.iter_mut().filter(|group| group.id == group_id);
        let Some(group) = matching.next() else {
            return Err("deferred tab workspace group is missing".into());
        };
        if matching.next().is_some() {
            return Err("deferred tab workspace group is ambiguous".into());
        }
        group.validate_selection(&self.tabs, before_path, after_path)?;
        group.collapsed = true;
        if self.groups != after.groups {
            return Err("deferred tab workspace does not contain the exact collapse update".into());
        }
        Ok(())
    }

    pub(in crate::source_closure::functional_frame_intake::validation::deferred) fn validate_expansion(
        mut self,
        after: Self,
        group_id: &str,
        active_path: &str,
    ) -> Result<(), String> {
        if self.version != 2
            || after.version != self.version
            || self.tabs != after.tabs
            || !same_expanded(&self.expanded_directories, &after.expanded_directories)
            || self.active_path.as_deref() != Some(active_path)
            || after.active_path.as_deref() != Some(active_path)
        {
            return Err("deferred tab workspace persistence does not match the frames".into());
        }
        let has_active_tab = self.tabs.iter().any(|tab| tab.path == active_path);
        let mut matching = self.groups.iter_mut().filter(|group| group.id == group_id);
        let Some(group) = matching.next() else {
            return Err("deferred tab workspace group is missing".into());
        };
        if matching.next().is_some() {
            return Err("deferred tab workspace group is ambiguous".into());
        }
        if !group.collapsed || group.contains(active_path) || !has_active_tab {
            return Err(
                "deferred tab workspace does not match expansion selection semantics".into(),
            );
        }
        group.collapsed = false;
        if self.groups != after.groups {
            return Err(
                "deferred tab workspace does not contain the exact expansion update".into(),
            );
        }
        Ok(())
    }

    pub(in crate::source_closure::functional_frame_intake::validation::deferred) fn validate_clear_active(
        mut self,
        after: Self,
        group_id: &str,
        before_path: &str,
    ) -> Result<(), String> {
        self.validate_clear_active_snapshot(&after, before_path)?;
        self.validate_clear_active_group(after, group_id, before_path)
    }

    pub(in crate::source_closure::functional_frame_intake::validation::deferred) fn validate_preserve_outside_active(
        mut self,
        after: Self,
        group_id: &str,
        active_path: &str,
    ) -> Result<(), String> {
        self.validate_preserve_outside_snapshot(&after, active_path)?;
        let mut matching = self.groups.iter_mut().filter(|group| group.id == group_id);
        let Some(group) = matching.next() else {
            return Err("deferred tab workspace group is missing".into());
        };
        if matching.next().is_some() {
            return Err("deferred tab workspace group is ambiguous".into());
        }
        if group.collapsed
            || !self.tabs.iter().any(|tab| tab.path == active_path)
            || group.contains(active_path)
        {
            return Err(
                "deferred tab workspace active document must remain outside the expanded group"
                    .into(),
            );
        }
        group.collapsed = true;
        if self.groups != after.groups {
            return Err(
                "deferred tab workspace does not contain only the exact collapse update".into(),
            );
        }
        Ok(())
    }

    fn validate_clear_active_snapshot(
        &self,
        after: &Self,
        before_path: &str,
    ) -> Result<(), String> {
        if self.version != 2
            || after.version != self.version
            || self.tabs != after.tabs
            || !same_expanded(&self.expanded_directories, &after.expanded_directories)
            || self.active_path.as_deref() != Some(before_path)
            || after.active_path.is_some()
        {
            return Err(
                "deferred tab workspace persistence does not match the cleared active frames"
                    .into(),
            );
        }
        Ok(())
    }

    fn validate_clear_active_group(
        &mut self,
        after: Self,
        group_id: &str,
        before_path: &str,
    ) -> Result<(), String> {
        let mut matching = self.groups.iter_mut().filter(|group| group.id == group_id);
        let Some(group) = matching.next() else {
            return Err("deferred tab workspace group is missing".into());
        };
        if matching.next().is_some() {
            return Err("deferred tab workspace group is ambiguous".into());
        }
        if group.collapsed
            || self.tabs.is_empty()
            || !self.tabs.iter().any(|tab| tab.path == before_path)
            || self.tabs.iter().any(|tab| !group.contains(&tab.path))
            || !group.contains(before_path)
        {
            return Err(
                "deferred tab workspace does not contain exclusively the active group members"
                    .into(),
            );
        }
        group.collapsed = true;
        if self.groups != after.groups {
            return Err("deferred tab workspace does not contain the exact collapse update".into());
        }
        Ok(())
    }
}

impl Group {
    fn validate_selection(&self, tabs: &[Tab], before: &str, after: &str) -> Result<(), String> {
        let first_outside = tabs.iter().find(|tab| !self.contains(&tab.path));
        if self.collapsed
            || !self.contains(before)
            || !tabs.iter().any(|tab| tab.path == before)
            || first_outside.map(|tab| tab.path.as_str()) != Some(after)
        {
            return Err(
                "deferred tab workspace does not match collapse selection semantics".into(),
            );
        }
        Ok(())
    }

    fn contains(&self, path: &str) -> bool {
        self.members.iter().any(|member| member == path)
    }
}
