struct Expected {
    surface_span: String,
    menu_span: String,
    menu_path: String,
    leaves: Vec<ExpectedLeaf>,
}

struct ExpectedLeaf {
    path: String,
    span: String,
    condition: String,
    labels: Vec<String>,
}

impl Expected {
    fn from_source(root: &Path) -> Result<Self, ContextMenuManifestError> {
        let context = read_source(root, CONTEXT_SOURCE)?;
        let code = read_source(root, CODE_SOURCE)?;
        let ingest = read_source(root, INGEST_SOURCE)?;
        let mut source = context;
        source.push('\n');
        source.push_str(&ingest);
        let menu_path = digest(MENU_PATH);
        let surface_span = span(CONTEXT_SOURCE, &source, "response.context_menu")?;
        let mut leaves = Vec::with_capacity(LEAF_COUNT);
        push_base_leaves(&mut leaves, &source, root)?;
        push_authoring_leaves(&mut leaves, &source, root)?;
        push_code_leaves(&mut leaves, &code)?;
        push_ingest_leaves(&mut leaves, &source, root)?;
        Ok(Self {
            surface_span: surface_span.clone(),
            menu_span: surface_span,
            menu_path,
            leaves,
        })
    }

    fn validate(&self, raw: &RawManifest) -> Result<(), ContextMenuManifestError> {
        if raw.leaves.len() != LEAF_COUNT
            || raw.surface.source_span_digest != self.surface_span
            || raw.menu.source_span_digest != self.menu_span
            || raw.menu.path_digest != self.menu_path
        {
            return Err(ContextMenuManifestError::Invalid);
        }
        validate_leaves(self, raw)?;
        Ok(())
    }
}

fn push_base_leaves(
    leaves: &mut Vec<ExpectedLeaf>,
    source: &str,
    root: &Path,
) -> Result<(), ContextMenuManifestError> {
    let locales = root.join(LOCALES);
    push_leaf(
        leaves,
        source,
        "save",
        "AppAction::SaveDocument",
        "always",
        &locales,
        "action.save",
    )?;
    push_leaf(
        leaves,
        source,
        "format",
        "AppAction::FormatMarkdownFile",
        "editable && extension_is_md_or_markdown",
        &locales,
        "action.format_markdown_file",
    )
}

fn push_authoring_leaves(
    leaves: &mut Vec<ExpectedLeaf>,
    source: &str,
    root: &Path,
) -> Result<(), ContextMenuManifestError> {
    let locales = root.join(LOCALES);
    for variant in direct_authoring_variants(source)? {
        let name = snake_case(variant);
        push_leaf(
            leaves,
            source,
            &name,
            &format!("MarkdownAuthoringOp::{variant}"),
            "selection_or_structural",
            &locales,
            &format!("search.command_author_{name}"),
        )?;
    }
    Ok(())
}

fn push_code_leaves(
    leaves: &mut Vec<ExpectedLeaf>,
    code: &str,
) -> Result<(), ContextMenuManifestError> {
    for kind in code_block_kinds(code)? {
        let path = format!("{MENU_PATH}/code_block/{}", kind.to_ascii_lowercase());
        leaves.push(ExpectedLeaf {
            path: digest(&path),
            span: span(CODE_SOURCE, code, &format!("Self::{kind} =>"))?,
            condition: digest("always"),
            labels: vec![code_label_digest(code, &kind)?],
        });
    }
    Ok(())
}

fn push_ingest_leaves(
    leaves: &mut Vec<ExpectedLeaf>,
    source: &str,
    root: &Path,
) -> Result<(), ContextMenuManifestError> {
    let locales = root.join(LOCALES);
    push_leaf(
        leaves,
        source,
        "image_file",
        "command_ingest_image_file",
        "always",
        &locales,
        "search.command_ingest_image_file",
    )?;
    push_leaf(
        leaves,
        source,
        "clipboard_image",
        "command_ingest_clipboard_image",
        "clipboard_image_available",
        &locales,
        "search.command_ingest_clipboard_image",
    )
}

fn validate_leaves(expected: &Expected, raw: &RawManifest) -> Result<(), ContextMenuManifestError> {
    let mut paths = BTreeSet::new();
    let mut spans = BTreeSet::new();
    for (actual, expected_leaf) in raw.leaves.iter().zip(&expected.leaves) {
        if actual.role != "Button"
            || actual.path_digest != expected_leaf.path
            || actual.source_span_digest != expected_leaf.span
            || actual.enabled_condition_digest != expected_leaf.condition
            || actual.parent_path_digest != expected.menu_path
            || actual.locale_label_digests != expected_leaf.labels
            || !paths.insert(actual.path_digest.clone())
            || !spans.insert(actual.source_span_digest.clone())
            || actual.locale_label_digests.is_empty()
            || actual
                .locale_label_digests
                .windows(2)
                .any(|pair| pair[0] >= pair[1])
            || actual
                .locale_label_digests
                .iter()
                .any(|value| !is_digest(value))
        {
            return Err(ContextMenuManifestError::Invalid);
        }
    }
    Ok(())
}

fn push_leaf(
    leaves: &mut Vec<ExpectedLeaf>,
    source: &str,
    name: &str,
    marker: &str,
    condition: &str,
    locales: &Path,
    key: &str,
) -> Result<(), ContextMenuManifestError> {
    leaves.push(ExpectedLeaf {
        path: digest(&format!("{MENU_PATH}/{name}")),
        span: span(CONTEXT_SOURCE, source, marker)?,
        condition: digest(condition),
        labels: locale_digests(locales, key)?,
    });
    Ok(())
}
