use super::super::reviewed_source::SourcePin;

pub(super) const RESPONSE: &str = "crates/katana-ui/src/app/url_source/types/response.rs";
pub(super) const DOCUMENT: &str = "crates/katana-ui/src/app/action/url_source/document.rs";
pub(super) const BROWSER: &str = "crates/katana-ui/src/app/action/html_navigation.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: RESPONSE,
        sha256: "sha256:cd75d2d07d92290902be79c8c6d346d5fb3188b35487e0fcbd6d5d0140c59fc3",
        lines: &[
            (26, "status: response.status,"),
            (
                37,
                "let source_url = self.final_document_url(&response_url)?;",
            ),
            (39, "if is_html_content_type(content_type.as_deref()) {"),
            (43, "return Err(HtmlSourceError::DocumentSource {"),
            (51, "return html_source(source_url, response.bytes);"),
            (
                53,
                "document_source(source_url, content_type, response.bytes)",
            ),
            (73, "Ok(FetchedUrlSource::Html(HtmlSource {"),
        ],
    },
    SourcePin {
        path: DOCUMENT,
        sha256: "sha256:e4eefa081db9e32d059de820593edc743eda47dc66dcce75ad7c1f7e38f46cce",
        lines: &[
            (14, "FetchedUrlSource::Html(source) => {"),
            (19, ".open_source(source.clone(), document_path.clone());"),
            (
                20,
                "self.replace_html_document(source, document_path, None);",
            ),
            (21, "}"),
            (36, "mime,"),
            (38, "} = source;"),
            (46, "Ok(source) => source,"),
            (47, "Err(error) => {"),
            (53, "self.state"),
            (68, "});"),
            (
                71,
                "self.state.initialize_tab_split_state(document_path.clone());",
            ),
            (
                74,
                "self.full_refresh_document_source(&document_path, surface_source, true);",
            ),
            (
                77,
                "pub(in crate::app::action) fn fail_html_source(&mut self, error: HtmlSourceError) {",
            ),
            (
                80,
                "self.state.layout.status_message = Some((message, StatusType::Error));",
            ),
            (81, "self.state.url_tab.fail(error);"),
            (93, "return;"),
        ],
    },
    SourcePin {
        path: BROWSER,
        sha256: "sha256:c7b181a593667a5005d5a3135570c5101de79c53d3873409a2cd089bd3d36801",
        lines: &[
            (
                100,
                "let browser_source = match katana_document_viewer::browser_session::HtmlBrowserSource::new(",
            ),
            (
                106,
                "self.state.layout.status_message = Some((error.to_string(), StatusType::Error));",
            ),
            (110, "self.replace_html_document_with_source("),
            (
                154,
                "source.origin.starts_with(\"http://\") || source.origin.starts_with(\"https://\");",
            ),
            (
                157,
                "katana_core::document::Document::new(document_path.clone(), source.raw_html);",
            ),
            (
                159,
                "self.state.document.open_documents[index].is_reference = is_remote;",
            ),
            (160, "self.state.document.active_doc_idx = Some(index);"),
            (
                171,
                "self.full_refresh_html_source(&document_path, browser_source);",
            ),
        ],
    },
];
