mod cleanup;
mod close;
mod collapse;
mod edit;
mod membership;
mod owner_pin;
mod path_references;
mod preparation;
mod reorder;
pub use reorder::{TextReorderError, TextReorderOutcome};
mod wire;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TextTabGroup {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    pub collapsed: bool,
    pub members: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedTextGroupCreation {
    pub group_id: String,
    pub to_open: Vec<std::path::PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextTabGroups {
    groups: Vec<TextTabGroup>,
}

impl TextTabGroups {
    pub fn new(groups: Vec<TextTabGroup>) -> Self {
        Self { groups }
    }

    pub fn groups(&self) -> &[TextTabGroup] {
        &self.groups
    }
}

impl TextTabGroup {
    pub fn is_demo(&self) -> bool {
        self.id == "demo"
    }
}
