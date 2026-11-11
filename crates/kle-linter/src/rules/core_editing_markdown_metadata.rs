use syn::ext::IdentExt;

const METADATA_SEGMENTS: &[&str] = &[
    "katana_markdown_linter",
    "MarkdownFormatter",
    "layout_lint_options",
];

pub(super) fn is_canonical_formatter_path(path: &syn::Path) -> bool {
    path.leading_colon.is_some()
        && path.segments.len() == METADATA_SEGMENTS.len()
        && path
            .segments
            .iter()
            .all(|segment| matches!(segment.arguments, syn::PathArguments::None))
        && path
            .segments
            .iter()
            .map(|segment| segment.ident.unraw().to_string())
            .eq(METADATA_SEGMENTS.iter().copied())
}

pub(super) fn is_forged_root_binding(item: &syn::ItemExternCrate) -> bool {
    item.rename.as_ref().is_some_and(|(_, rename)| {
        rename.unraw() == "katana_markdown_linter" && item.ident.unraw() != "katana_markdown_linter"
    })
}

#[cfg(test)]
#[path = "core_editing_markdown_metadata_tests.rs"]
mod tests;
