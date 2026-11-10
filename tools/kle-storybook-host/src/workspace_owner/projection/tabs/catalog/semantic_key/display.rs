use super::CatalogSemanticKey;

impl CatalogSemanticKey {
    pub(in crate::workspace_owner) fn same_except_group_attributes(&self, other: &Self) -> bool {
        let mut adjusted = self.clone();
        if adjusted.groups.len() != other.groups.len() {
            return false;
        }
        for (old, new) in adjusted.groups.iter_mut().zip(&other.groups) {
            old.name.clone_from(&new.name);
            old.color_hex.clone_from(&new.color_hex);
        }
        adjusted == *other
    }
}
