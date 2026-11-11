use super::patterns;

pub(super) fn forbidden_dependency(name: &str) -> bool {
    patterns::FORBIDDEN_DEPENDENCIES.contains(&name)
        || matches!(
            name,
            "accesskit" | "ecolor" | "emath" | "epaint" | "egui_extras"
        )
}

pub(super) fn path_error(parts: &[String]) -> Option<&'static str> {
    if allowed_api(parts) {
        return None;
    }
    if parts.iter().any(|name| forbidden_dependency(name)) {
        return Some("direct UI dependency is forbidden");
    }
    if parts.iter().any(|name| name == "egui") {
        return Some("UI API outside the closed driver surface");
    }
    if !driver_observation_path(parts)
        && parts
            .iter()
            .any(|name| patterns::is_renderer_definition(name))
    {
        return Some("renderer/font/raster reference is forbidden");
    }
    if parts
        .iter()
        .any(|name| patterns::is_widget_type(name) || name == "Label")
    {
        return Some("noncanonical widget type is forbidden");
    }
    if parts.last().is_some_and(|name| widget_method(name)) {
        return Some("qualified widget method is forbidden");
    }
    None
}

fn driver_observation_path(parts: &[String]) -> bool {
    let names = parts.iter().map(String::as_str).collect::<Vec<_>>();
    let names = names.as_slice();
    let shared = [
        "crate",
        "search_navigation",
        "rendered_root_tests",
        "support",
    ];
    let names = names.strip_prefix(&shared).unwrap_or(names);
    matches!(
        names,
        ["render"]
            | [
                "render",
                "GutterTarget"
                    | "access_tree"
                    | "editor_bounds"
                    | "last_visible_gutter_button"
                    | "pointer_click"
                    | "pointer_move"
                    | "pointer_press"
                    | "pointer_release"
                    | "render"
                    | "visible_button"
                    | "button_by_label"
                    | "assert_target_visible"
            ]
    )
}

pub(super) fn widget_definition(name: &str) -> bool {
    if patterns::is_widget_type(name) {
        return true;
    }
    let chars = name.chars().collect::<Vec<_>>();
    let mut word = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        let previous = index.checked_sub(1).and_then(|index| chars.get(index));
        let next = chars.get(index + 1);
        let boundary = !ch.is_ascii_alphanumeric()
            || (ch.is_ascii_uppercase()
                && previous.is_some_and(|previous| {
                    previous.is_ascii_lowercase()
                        || previous.is_ascii_digit()
                        || next.is_some_and(|next| next.is_ascii_lowercase())
                }));
        if boundary {
            if widget_word(&word) {
                return true;
            }
            word.clear();
        }
        if ch.is_ascii_alphanumeric() {
            word.push(ch);
        }
    }
    widget_word(&word)
}

fn widget_word(word: &str) -> bool {
    patterns::is_widget_type(word) || word.eq_ignore_ascii_case("label")
}

include!("storybook_host_guard_test_policy_api.rs");
