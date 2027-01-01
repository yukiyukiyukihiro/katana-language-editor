const KUC_TYPES: &[&str] = &[
    "EguiTextCommandSurfaceHostRoot",
    "EguiTextCommandSurfaceHostRootFrame",
    "EguiTextCommandSurfaceRootFactory",
    "EguiTextCommandSurfaceHostProjectionLease",
    "EguiTextCommandSurfaceRootEventBatchDispatchError",
    "EguiTextCommandSurfaceRootEventTransport",
    "KucOpaqueHostEffectBatch",
    "KucOpaqueHostEffectError",
    "KucRootEventBatchDispatcher",
    "KucRootEventBatchForwarder",
    "KucUiSelectionObservation",
    "KucUiSelectionSnapshot",
    "KucUiSelectionPhase",
    "TabStripGroupTarget",
];

pub(super) fn allowed_api(parts: &[String]) -> bool {
    let names = parts.iter().map(String::as_str).collect::<Vec<_>>();
    match names.as_slice() {
        ["katana_ui_core", "egui", "text_command_surface", ty] => KUC_TYPES.contains(ty),
        ["katana_ui_core", "egui", "text_command_surface", ty, member] => kuc_member(ty, member),
        ["egui", ty] => EGUI_TYPES.contains(ty),
        ["egui", "accesskit", ty] if AX_TYPES.contains(ty) => true,
        ["egui", "accesskit", "ActionRequest" | "Action" | "TreeId"] => true,
        ["egui", "accesskit", "Rect", "default"] => true,
        ["egui", "accesskit", "Action", "Click"] => true,
        ["egui", "accesskit", "TreeId", "ROOT"] => true,
        ["egui", "accesskit", "Role", role] => ax_role(role),
        ["egui", ty, member] => egui_member(ty, member),
        _ => false,
    }
}

fn kuc_member(ty: &str, member: &str) -> bool {
    /* WHY: 観測型の許可を任意の生成・描画APIや未知phaseへ広げない。 */
    matches!(
        (ty, member),
        ("TabStripGroupTarget", "from_opaque_bytes")
            | ("EguiTextCommandSurfaceRootFactory", "new")
            | ("KucUiSelectionPhase", "BeforeInput" | "AfterInput")
    )
}

fn ax_role(role: &str) -> bool {
    matches!(
        role,
        "Button" | "TextInput" | "MultilineTextInput" | "Label"
    )
}

pub(super) fn widget_method(name: &str) -> bool {
    patterns::FORBIDDEN_WIDGET_METHODS.contains(&name) || EXTRA_WIDGET_METHODS.contains(&name)
}

const EXTRA_WIDGET_METHODS: &[&str] = &[
    "label",
    "heading",
    "separator",
    "colored_label",
    "monospace",
    "small",
    "strong",
    "weak",
    "code",
    "link",
    "hyperlink",
    "hyperlink_to",
    "add_sized",
    "add_space",
    "add_enabled_ui",
    "allocate_ui",
    "allocate_ui_at_rect",
    "allocate_ui_with_layout",
    "allocate_painter",
    "allocate_rect",
    "allocate_response",
    "allocate_exact_size",
    "allocate_at_least",
    "scope",
    "scope_builder",
    "with_layout",
    "horizontal_wrapped",
    "vertical_centered",
    "vertical_centered_justified",
    "vertical_scroll",
    "scroll_to_cursor",
    "collapsing",
    "menu",
    "menu_bar",
    "selectable_value",
    "toggle_value",
    "radio_value",
    "interact",
    "painter",
    "put",
    "place",
    "fonts",
    "fonts_mut",
    "set_fonts",
    "load_texture",
    "run",
    "tessellate",
    "show_viewport_immediate",
    "show_viewport_deferred",
    "tooltip",
    "tooltip_text",
    "on_hover_ui",
    "on_hover_ui_at_pointer",
    "on_hover_text",
];

const EGUI_TYPES: &[&str] = &[
    "Context",
    "Event",
    "FullOutput",
    "ImeEvent",
    "Key",
    "Modifiers",
    "Pos2",
    "PointerButton",
    "RawInput",
    "Rect",
    "Vec2",
    "CentralPanel",
];
const AX_TYPES: &[&str] = &["Node", "Role", "TreeUpdate", "Rect"];

fn egui_member(ty: &str, member: &str) -> bool {
    match ty {
        "Context" | "CentralPanel" | "RawInput" => member == "default",
        "Pos2" | "Vec2" => matches!(member, "new" | "ZERO"),
        "Rect" => matches!(member, "from_min_max" | "from_min_size" | "default"),
        "PointerButton" => matches!(member, "Primary" | "Secondary"),
        "Key" => matches!(member, "A" | "ArrowLeft" | "Backspace" | "Escape"),
        "Modifiers" => member == "NONE",
        "Event" => matches!(
            member,
            "PointerMoved" | "PointerButton" | "Key" | "Text" | "Ime" | "AccessKitActionRequest"
        ),
        "ImeEvent" => matches!(member, "Preedit" | "Commit"),
        _ => false,
    }
}
