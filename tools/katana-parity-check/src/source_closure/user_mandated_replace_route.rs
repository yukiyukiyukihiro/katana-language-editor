use super::fixed_reference::SdkSourceRoot;

#[path = "user_mandated_replace_route_inventory.rs"]
mod inventory;
use super::fingerprint::sha256_hex;
pub(super) use inventory::inventory_sha256;
use inventory::is_ui_source;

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

#[cfg(test)]
#[path = "user_mandated_replace_route_test_support.rs"]
mod tests_support;

#[cfg(test)]
mod tests {
    use super::tests_support;

    #[test]
    fn fixed_checkout_contains_only_the_single_span_resolver() -> Result<(), String> {
        tests_support::fixed_checkout_contains_only_the_single_span_resolver()
    }

    #[test]
    fn accepts_a_single_span_resolver_without_a_ui_origin() -> Result<(), String> {
        tests_support::accepts_a_single_span_resolver_without_a_ui_origin()
    }

    #[test]
    fn rejects_a_general_replace_all_action() {
        tests_support::rejects_a_general_replace_all_action()
    }

    #[test]
    fn rejects_a_replace_control_origin() {
        tests_support::rejects_a_replace_control_origin()
    }

    #[test]
    fn rejects_an_unqualified_replace_constructor() {
        tests_support::rejects_an_unqualified_replace_constructor()
    }
}
