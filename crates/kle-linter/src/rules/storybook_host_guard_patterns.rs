use syn::ext::IdentExt;

pub(super) const FORBIDDEN_DEPENDENCIES: &[&str] = &[
    "eframe",
    "fontdb",
    "resvg",
    "tiny_skia",
    "swash",
    "fontdue",
    "rustybuzz",
];

pub(super) const FORBIDDEN_WIDGET_METHODS: &[&str] = &[
    "add",
    "add_enabled",
    "button",
    "checkbox",
    "color_edit_button_srgba",
    "horizontal",
    "image",
    "menu_button",
    "radio",
    "selectable_label",
    "text_edit_multiline",
    "text_edit_singleline",
    "vertical",
];

const FORBIDDEN_WIDGET_TYPES: &[&str] = &[
    "area",
    "button",
    "centralpanel",
    "checkbox",
    "color32",
    "colorimage",
    "combobox",
    "dragvalue",
    "fontfamily",
    "fontid",
    "frame",
    "galley",
    "grid",
    "mesh",
    "painter",
    "pos2",
    "rect",
    "scrollarea",
    "shape",
    "sidepanel",
    "slider",
    "texturehandle",
    "textureid",
    "textedit",
    "textshape",
    "topbottompanel",
    "widget",
    "window",
];

const FORBIDDEN_IMPLEMENTATION_WORDS: &[&str] = &[
    "font",
    "glyph",
    "paint",
    "painter",
    "raster",
    "rasterize",
    "render",
    "renderer",
];

pub(super) fn is_widget_type(name: &str) -> bool {
    FORBIDDEN_WIDGET_TYPES.contains(&name.to_ascii_lowercase().as_str())
}

pub(super) fn is_renderer_definition(name: &str) -> bool {
    let tokens = split_identifier(name);
    FORBIDDEN_IMPLEMENTATION_WORDS
        .iter()
        .any(|word| tokens.iter().any(|token| token == word))
        || tokens.windows(2).any(|pair| pair == ["hit", "test"])
}

pub(super) fn is_ui_receiver(receiver: &syn::Expr) -> bool {
    match receiver {
        syn::Expr::Path(path) => path.path.segments.last().is_some_and(|segment| {
            matches!(segment.ident.unraw().to_string().as_str(), "ui" | "painter")
        }),
        _ => false,
    }
}

pub(super) fn visit_use_tree(
    visitor: &mut super::Visitor,
    tree: &syn::UseTree,
    prefix: &mut Vec<syn::Ident>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            prefix.push(path.ident.clone());
            visit_use_tree(visitor, &path.tree, prefix);
            prefix.pop();
        }
        syn::UseTree::Name(name) => check_use_leaf(visitor, prefix, &name.ident),
        syn::UseTree::Rename(rename) => check_use_leaf(visitor, prefix, &rename.ident),
        syn::UseTree::Group(group) => {
            for item in &group.items {
                visit_use_tree(visitor, item, prefix);
            }
        }
        syn::UseTree::Glob(star) => check_glob(visitor, prefix, star),
    }
}

fn check_use_leaf(visitor: &mut super::Visitor, prefix: &[syn::Ident], ident: &syn::Ident) {
    let mut segments = prefix.to_vec();
    segments.push(ident.clone());
    visitor.check_path_segments(&segments);
}

fn check_glob(visitor: &mut super::Visitor, prefix: &[syn::Ident], star: &syn::UseGlob) {
    visitor.check_path_segments(prefix);
    let names: Vec<_> = prefix
        .iter()
        .map(|ident| ident.unraw().to_string())
        .collect();
    if names == ["katana_ui_core", "egui"]
        || (names.len() == 1 && visitor.egui_aliases.contains(&names[0]))
    {
        visitor.reject(
            &syn::Ident::new("glob", star.star_token.span),
            "ambiguous KUC egui glob import",
        );
    }
}

fn split_identifier(name: &str) -> Vec<String> {
    let chars: Vec<char> = name.chars().collect();
    let mut tokens = Vec::new();
    let mut current = String::new();
    for (index, ch) in chars.iter().copied().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            push_token(&mut tokens, &mut current);
        } else {
            if camel_boundary(&current, ch, chars.get(index + 1).copied()) {
                push_token(&mut tokens, &mut current);
            }
            current.push(ch);
        }
    }
    push_token(&mut tokens, &mut current);
    tokens
}

fn camel_boundary(current: &str, ch: char, next: Option<char>) -> bool {
    ch.is_ascii_uppercase()
        && current.chars().last().is_some_and(|last| {
            last.is_ascii_lowercase()
                || last.is_ascii_digit()
                || (last.is_ascii_uppercase() && next.is_some_and(|next| next.is_ascii_lowercase()))
        })
}

fn push_token(tokens: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        tokens.push(std::mem::take(current).to_ascii_lowercase());
    }
}
