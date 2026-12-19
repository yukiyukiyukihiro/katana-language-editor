use super::super::reviewed_source::{SourcePin, inspect_sources};

pub(super) const ACTION: &str = "crates/katana-ui/src/app/action/mod.rs";
pub(super) const OUTER: &[SourcePin] = &[SourcePin {
    path: ACTION,
    sha256: "sha256:e69516184484471a5e3fe8c86c3b56e579d48bb8ec0513ea4b39b56172f8dc2a",
    lines: &[
        (88, ".map(|d| &d.path)"),
        (
            90,
            "self.tab_previews.retain(|t| open_paths.contains(&t.path));",
        ),
        (
            94,
            ".retain(|tab| open_paths.contains(&tab.document_path));",
        ),
        (98, "self.dispatch_action(ctx, action);"),
        (99, "self.cleanup_closed_tab_previews();"),
        (105, "if !doc.is_loaded || !has_preview {"),
        (110, "self.handle_select_document(path, true);"),
        (112, "self.close_diff_review_if_tab_removed();"),
    ],
}];

pub(super) fn verify(read: impl Fn(&str) -> Result<Vec<u8>, String>) -> Result<(), String> {
    inspect_sources(OUTER, read).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_closure::fixed_reference::SdkSourceRoot;

    #[test]
    fn bulk_close_outer_cleanup_is_required_after_dispatch() -> Result<(), String> {
        let sdk = SdkSourceRoot::open_default()?;
        verify(|path| sdk.read(path))?;
        let error = verify(|path| {
            assert_eq!(path, ACTION);
            let bytes = sdk.read(path)?;
            let source = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
            Ok(source
                .replace("self.cleanup_closed_tab_previews();", "")
                .into_bytes())
        })
        .expect_err("missing outer cleanup must reject source");
        assert_eq!(error, format!("reviewed source differs: {ACTION}"));
        Ok(())
    }
}
