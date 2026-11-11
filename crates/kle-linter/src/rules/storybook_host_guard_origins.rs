use std::collections::HashSet;

#[path = "storybook_host_guard_origins/collectors.rs"]
mod collectors;

const ROOT: &str = "katana_ui_core";
const DTO: &str = "TextSurfaceAnnotationPaint";
const PREFIX: &[&str] = &[ROOT, "egui", "text_surface"];
const UI_STATE_DTO: &str = "UiStateId";
const UI_STATE_PATH: &[&str] = &[ROOT, "render_model", UI_STATE_DTO];

pub(super) struct DtoOrigins {
    aliases: HashSet<String>,
    shadows: HashSet<String>,
    ambiguous: bool,
}

impl DtoOrigins {
    pub(super) fn from_file(file: &syn::File) -> Self {
        let collected = collectors::collect(file);
        Self {
            aliases: collected.aliases,
            shadows: collected.shadows,
            ambiguous: collected.ambiguous,
        }
    }
    pub(super) fn is_dto_type_path(&self, path: &[String], current: &str) -> bool {
        if self.ambiguous || self.shadows.contains(ROOT) {
            return false;
        }
        let path = constructor_type_path(path);
        if is_canonical_dto_path(path, current) {
            return true;
        }
        path.len() == 1
            && current == path[0]
            && self.aliases.contains(&path[0])
            && !self.shadows.contains(&path[0])
    }
    pub(super) fn invalid_candidate_index(&self, path: &[String]) -> Option<usize> {
        let first = path.first()?;
        if self.aliases.contains(first)
            && (self.shadows.contains(first) || self.ambiguous || self.shadows.contains(ROOT))
        {
            Some(0)
        } else if first == ROOT && self.shadows.contains(ROOT) {
            path.iter().position(|name| name == DTO).or(Some(0))
        } else {
            None
        }
    }
}

fn is_canonical_dto_path(path: &[String], current: &str) -> bool {
    (current == DTO
        && path
            .iter()
            .map(String::as_str)
            .eq(PREFIX.iter().copied().chain([DTO])))
        || (path
            .iter()
            .map(String::as_str)
            .eq(UI_STATE_PATH.iter().copied())
            && (current == "render_model" || current == UI_STATE_DTO))
}

fn constructor_type_path(path: &[String]) -> &[String] {
    if path.last().is_some_and(|name| name == "new") {
        &path[..path.len() - 1]
    } else {
        path
    }
}
