use super::super::super::DIRECT_AUTHORING_COUNT;

pub(super) fn derive_direct_authoring_ops(source: &str) -> Result<Vec<String>, String> {
    let mut variants = Vec::new();
    let mut search_start = 0;
    while let Some(relative_start) = source[search_start..].find("Self::author_button(") {
        let start = search_start + relative_start;
        let (variant, body_end) = parse_author_button_variant(source, start)?;
        if variant.is_empty() || variant == "CodeBlock" {
            return Err("direct authoring source contains an invalid or container variant".into());
        }
        if variants.iter().any(|known| known == &variant) {
            return Err(format!(
                "fixed direct authoring source contains duplicate variant {variant}"
            ));
        }
        variants.push(variant);
        search_start = body_end + 2;
    }
    if variants.len() != DIRECT_AUTHORING_COUNT {
        return Err(format!(
            "fixed direct authoring inventory must contain {DIRECT_AUTHORING_COUNT} leaves, got {}",
            variants.len()
        ));
    }
    Ok(variants)
}

fn parse_author_button_variant(source: &str, start: usize) -> Result<(String, usize), String> {
    let body_start = start + "Self::author_button(".len();
    let body_end = source[body_start..]
        .find(");")
        .map(|offset| body_start + offset)
        .ok_or_else(|| "author_button call is not terminated".to_string())?;
    let body = &source[body_start..body_end];
    let marker = "MarkdownAuthoringOp::";
    let marker_start = body
        .find(marker)
        .ok_or_else(|| "author_button call is missing MarkdownAuthoringOp variant".to_string())?;
    let variant = body[marker_start + marker.len()..]
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_string();
    Ok((variant, body_end))
}
use super::{ContextMenuLeaf, add_leaf_with_label_key, snake_case};

pub(super) fn add_authoring_leaves(
    leaves: &mut Vec<ContextMenuLeaf>,
    source: &str,
    locales: &[(String, Vec<u8>)],
    authoring_ops: &[String],
) -> Result<(), String> {
    for variant in authoring_ops {
        let name = snake_case(variant);
        let label_key = format!("search.command_author_{name}");
        add_leaf_with_label_key(
            leaves,
            source,
            locales,
            &name,
            &format!("MarkdownAuthoringOp::{variant}"),
            "selection_or_structural",
            &label_key,
        )?;
    }
    Ok(())
}
