use super::super::reviewed_source::SourcePin;

pub(super) const UI: &str = "crates/katana-ui/src/views/top_bar/url_source.rs";
pub(super) const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
pub(super) const REQUEST: &str = "crates/katana-ui/src/app/action/url_source.rs";
pub(super) const VALIDATION: &str = "crates/katana-ui/src/app/url_source/types.rs";
pub(super) const STATE: &str = "crates/katana-ui/src/state/url_tab.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: UI,
        sha256: "sha256:8777a0b8b8b7d7bb4c257048332754a93a73d616190be7bd80fff219e50788e7",
        lines: &[
            (
                14,
                "let response = ui.add(egui::TextEdit::singleline(&mut state.input).desired_width(",
            ),
            (19, ".clicked()"),
            (20, "|| (response.lost_focus()"),
            (22, "if open && !state.input.trim().is_empty() {"),
            (
                23,
                "action = Some(AppAction::OpenUrl(state.input.clone()));",
            ),
            (26, "if !state.history.is_empty() {"),
            (36, ".clicked()"),
            (38, "state.input = url;"),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[(
            20,
            "AppAction::OpenUrl(url) => self.handle_open_url(ctx, url),",
        )],
    },
    SourcePin {
        path: REQUEST,
        sha256: "sha256:accbc9f7e6acdfab035cf2e75c0e4a573a02a99a4a73a21d8cb7e2ac812e16c4",
        lines: &[
            (
                13,
                "if url::Url::parse(input.trim()).is_ok_and(|url| url.scheme() == \"file\") {",
            ),
            (14, "self.open_local_html_url(&input);"),
            (17, "let url = match ValidatedHttpUrl::parse(&input) {"),
            (
                20,
                "self.fail_html_source(HtmlSourceError::InvalidUrl(error));",
            ),
            (25, "self.fetch_html_url(ctx, url, None);"),
            (
                29,
                "let source = match ValidatedLocalHtmlUrl::parse(input) {",
            ),
            (36, "let path = match source.path().canonicalize() {"),
            (45, "};"),
            (
                54,
                "let canonical_url = match source.canonical_url_for(&path) {",
            ),
            (
                61,
                "if katana_core::workspace::TreeEntry::path_is_document(&path) {",
            ),
            (63, "self.state.url_tab.input = canonical_url;"),
            (68, "let raw_html = match std::fs::read_to_string(&path) {"),
            (79, "self.state.url_tab.open_source("),
            (87, "FileOpenOps::open_in_current_workspace(self, path);"),
            (101, ".push_back(PendingUrlRequest {"),
            (
                105,
                "deadline: std::time::Instant::now() + URL_SOURCE_TIMEOUT,",
            ),
            (108, "self.state.url_tab.is_loading = true;"),
            (113, "ehttp::streaming::fetch("),
            (
                114,
                "ehttp::Request::get(url.as_str()).with_timeout(Some(URL_SOURCE_TIMEOUT)),",
            ),
            (119, "let _ = sender.send(result);"),
            (
                130,
                "self.apply_fetched_url_source(source, request.target_document);",
            ),
            (136, "self.fail_html_source(error);"),
            (141, "if std::time::Instant::now() >= request.deadline {"),
            (142, "self.fail_html_source(HtmlSourceError::Timeout {"),
            (
                154,
                "self.state.url_tab.pending_url_requests.push_front(request);",
            ),
            (158, "Err(std::sync::mpsc::TryRecvError::Disconnected) => {"),
            (159, "self.fail_html_source(HtmlSourceError::Network("),
        ],
    },
    SourcePin {
        path: VALIDATION,
        sha256: "sha256:899bc2d143c5e243090b2ff97fff2c8f21d260a478b5699a990fcc256167fa60",
        lines: &[
            (
                27,
                "pub fn parse(input: &str) -> Result<Self, UrlValidationError> {",
            ),
            (33, "if parsed.scheme() != \"file\" {"),
            (
                38,
                ".is_some_and(|host| !host.is_empty() && host != \"localhost\")",
            ),
            (40, "return Err(UrlValidationError::UnsupportedFileHost);"),
            (43, ".to_file_path()"),
            (
                70,
                "pub fn parse(input: &str) -> Result<Self, UrlValidationError> {",
            ),
            (
                77,
                ".any(|character| character.is_whitespace() || character.is_control())",
            ),
            (83, "if !matches!(parsed.scheme(), \"http\" | \"https\") {"),
            (86, "if parsed.host().is_none() {"),
        ],
    },
    SourcePin {
        path: STATE,
        sha256: "sha256:b17295bae9618e92199c41ee7af6a869989aea56641dc5193a0c06d369ba6433",
        lines: &[
            (
                80,
                "pub fn open_source(&mut self, source: HtmlSource, document_path: std::path::PathBuf) {",
            ),
            (84, "self.record_history(&source.source_url);"),
            (89, ".position(|tab| tab.document_path == document_path)"),
            (95, "self.active_tab = Some(index);"),
            (97, "self.tabs.push(UrlTab {"),
            (
                122,
                "pub fn open_document_source(&mut self, source_url: String, document_path: std::path::PathBuf) {",
            ),
            (
                144,
                "pub(crate) fn cancel_pending_url_requests(&mut self) {",
            ),
            (145, "self.pending_url_requests.clear();"),
            (149, "pub fn fail(&mut self, error: HtmlSourceError) {"),
            (155, "self.history.retain(|entry| entry != url);"),
            (157, "self.history.truncate(MAX_URL_HISTORY);"),
        ],
    },
];
