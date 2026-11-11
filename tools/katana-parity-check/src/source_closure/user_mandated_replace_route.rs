use super::{fingerprint::sha256_hex, fixed_reference::SdkSourceRoot};

pub(super) const REVIEWED_TREE_SHA256: &str =
    "sha256:0890fa788d5d6ea673762fe557f177726073beccb68956439a2e266bbfa063a1";
const UI_ROOT: &str = "crates/katana-ui/src";
pub(super) const ACTION_TYPES: &str = "crates/katana-ui/src/app_action_types.rs";
pub(super) const ACTION_DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
pub(super) const DOCUMENT_EDIT: &str = "crates/katana-ui/src/app/document_edit.rs";
const DOCUMENT_SEARCH: &str = "crates/katana-ui/src/views/top_bar/search.rs";

pub(crate) struct UserMandatedReplaceRouteAudit;

impl UserMandatedReplaceRouteAudit {
    pub(crate) fn validate() -> Result<(), String> {
        let root = super::fixed_reference::fixed_reference_root()?;
        ReplaceRouteSources::read(&SdkSourceRoot::open(root)?)?.validate()
    }
}

#[derive(Default)]
struct ReplaceRouteSources {
    action_types: String,
    action_dispatch: String,
    document_edit: String,
    document_search: String,
    qualified_replace_mentions: Vec<String>,
    replace_struct_mentions: Vec<String>,
    replace_all_mentions: Vec<String>,
}

impl ReplaceRouteSources {
    fn read(sdk: &SdkSourceRoot) -> Result<Self, String> {
        let mut sources = Self::default();
        let mut hashes = Vec::new();
        for path in sdk
            .directory_tree_paths(UI_ROOT)?
            .into_iter()
            .filter(|path| is_ui_source(path))
        {
            let text = String::from_utf8(sdk.read(&path)?)
                .map_err(|error| format!("fixed Replace source is not UTF-8: {path}: {error}"))?;
            let hash = sha256_hex(text.as_bytes());
            sources.record_mentions(&path, &text);
            match path.as_str() {
                ACTION_TYPES => sources.action_types = text,
                ACTION_DISPATCH => sources.action_dispatch = text,
                DOCUMENT_EDIT => sources.document_edit = text,
                DOCUMENT_SEARCH => sources.document_search = text,
                _ => {}
            }
            hashes.push((path, hash));
        }
        if inventory_sha256(
            hashes
                .iter()
                .map(|(path, hash)| (path.as_str(), hash.as_str())),
        ) != REVIEWED_TREE_SHA256
        {
            return Err("fixed Replace source inventory differs from the reviewed tree".into());
        }
        Ok(sources)
    }

    fn record_mentions(&mut self, path: &str, text: &str) {
        for (needle, mentions) in [
            (
                "AppAction::ReplaceText",
                &mut self.qualified_replace_mentions,
            ),
            ("ReplaceText {", &mut self.replace_struct_mentions),
            ("ReplaceAll", &mut self.replace_all_mentions),
        ] {
            if text.contains(needle) {
                mentions.push(path.into());
            }
        }
    }

    fn validate(&self) -> Result<(), String> {
        self.validate_action_type()?;
        self.validate_replace_all_route()?;
        self.validate_dispatch()?;
        self.validate_document_edit()?;
        self.validate_search_ui()?;
        self.validate_source_mentions()
    }

    fn validate_action_type(&self) -> Result<(), String> {
        if !self.action_types.contains("ReplaceText {") {
            return Err("fixed KatanA is missing the ReplaceText single-span resolver".into());
        }
        Ok(())
    }

    fn validate_replace_all_route(&self) -> Result<(), String> {
        if !self.replace_all_mentions.is_empty() {
            return Err(format!(
                "fixed KatanA must not expose a general ReplaceAll route; mentions: {}",
                self.replace_all_mentions.join(", ")
            ));
        }
        Ok(())
    }

    fn validate_dispatch(&self) -> Result<(), String> {
        if !self
            .action_dispatch
            .contains("AppAction::ReplaceText { span, replacement }")
            || !self
                .action_dispatch
                .contains("self.handle_replace_text(ctx, span, replacement)")
        {
            return Err("ReplaceText dispatch must remain a single-span host resolver".into());
        }
        Ok(())
    }

    fn validate_document_edit(&self) -> Result<(), String> {
        if !self.document_edit.contains("span: std::ops::Range<usize>")
            || !self
                .document_edit
                .contains("updated.replace_range(span, &replacement)")
        {
            return Err("ReplaceText handler must retain host-owned span replacement".into());
        }
        Ok(())
    }

    fn validate_search_ui(&self) -> Result<(), String> {
        if self
            .document_search
            .to_ascii_lowercase()
            .contains("replace")
        {
            return Err("fixed document search must not claim a general replace control".into());
        }
        Ok(())
    }

    fn validate_source_mentions(&self) -> Result<(), String> {
        if self.qualified_replace_mentions.as_slice() != [ACTION_DISPATCH] {
            return Err(format!(
                "ReplaceText must have no fixed KatanA UI origin; qualified mentions: {}",
                self.qualified_replace_mentions.join(", ")
            ));
        }
        if self.replace_struct_mentions.as_slice() != [ACTION_DISPATCH, ACTION_TYPES] {
            return Err(format!(
                "ReplaceText construction must have no fixed KatanA UI origin; mentions: {}",
                self.replace_struct_mentions.join(", ")
            ));
        }
        Ok(())
    }
}

pub(super) fn inventory_sha256<'a>(files: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let mut inventory = String::new();
    for (path, hash) in files.filter(|(path, _)| is_ui_source(path)) {
        inventory.push_str(path);
        inventory.push('\0');
        inventory.push_str(hash);
        inventory.push('\n');
    }
    sha256_hex(inventory.as_bytes())
}

fn is_ui_source(path: &str) -> bool {
    path.strip_prefix(UI_ROOT)
        .is_some_and(|relative| relative.starts_with('/') && relative.ends_with(".rs"))
}

#[cfg(test)]
mod tests {
    use super::{ACTION_DISPATCH, ReplaceRouteSources};

    #[test]
    fn fixed_checkout_contains_only_the_single_span_resolver() -> Result<(), String> {
        super::UserMandatedReplaceRouteAudit::validate()
    }

    fn sources() -> ReplaceRouteSources {
        ReplaceRouteSources {
            action_types: "ReplaceText { span: Range<usize>, replacement: String }".into(),
            action_dispatch: "AppAction::ReplaceText { span, replacement } self.handle_replace_text(ctx, span, replacement)".into(),
            document_edit: "span: std::ops::Range<usize> updated.replace_range(span, &replacement)".into(),
            document_search: "DocSearchNext DocSearchPrev".into(),
            qualified_replace_mentions: vec![ACTION_DISPATCH.into()],
            replace_struct_mentions: vec![ACTION_DISPATCH.into(), super::ACTION_TYPES.into()],
            replace_all_mentions: Vec::new(),
        }
    }

    #[test]
    fn accepts_a_single_span_resolver_without_a_ui_origin() -> Result<(), String> {
        sources().validate()
    }

    #[test]
    fn rejects_a_general_replace_all_action() {
        let mut sources = sources();
        sources.replace_all_mentions.push("views/search.rs".into());
        assert!(sources.validate().is_err());
    }

    #[test]
    fn rejects_a_replace_control_origin() {
        let mut sources = sources();
        sources
            .qualified_replace_mentions
            .push("views/search.rs".into());
        assert!(sources.validate().is_err());
    }

    #[test]
    fn rejects_an_unqualified_replace_constructor() {
        let mut sources = sources();
        sources
            .replace_struct_mentions
            .push("views/search.rs".into());
        assert!(sources.validate().is_err());
    }
}
