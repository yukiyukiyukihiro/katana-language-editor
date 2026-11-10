use super::TextTabGroups;

impl TextTabGroups {
    pub fn rename(&mut self, id: &str, name: String) {
        if let Some(group) = self.groups.iter_mut().find(|group| group.id == id) {
            group.name = name;
        }
    }

    pub fn recolor(&mut self, id: &str, color: String) {
        if let Some(group) = self.groups.iter_mut().find(|group| group.id == id) {
            group.color_hex = color;
        }
    }
}
