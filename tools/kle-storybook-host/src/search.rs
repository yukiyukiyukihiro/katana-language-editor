use crate::host::{HostError, State};
use katana_language_editor::search::{SearchEngine, SearchError, SearchResults};
use katana_ui_core::{
    egui::text_command_surface::EguiTextCommandSurfaceSearchPresentation,
    molecule::command_chrome::{
        CommandChromeCapability, CommandChromeSearchPresentation, CommandChromeText,
        SearchControlCapabilities, SearchControlIcons, SearchControlStrings,
        SearchNavigationFocusScope, SearchResultSummaryTemplate,
    },
    molecule::structured::{ReplaceMode, SearchOptions},
    text_surface::{TextSurfaceFocusRequest, TextSurfaceFocusRequestToken},
};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchState {
    pub query: String,
    pub replacement: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub(crate) validation_error: Option<String>,
}

impl State {
    pub(crate) fn request_query_focus(&mut self) -> Result<(), HostError> {
        self.query_focus_generation = self
            .query_focus_generation
            .checked_add(1)
            .ok_or(HostError::RevisionOverflow)?;
        Ok(())
    }

    pub(crate) fn query_focus_request(&self) -> Option<TextSurfaceFocusRequest> {
        (self.query_focus_generation != 0).then(|| {
            TextSurfaceFocusRequest::new(
                TextSurfaceFocusRequestToken::new(format!(
                    "kle.search.open-focus.{}",
                    self.query_focus_generation
                )),
                true,
            )
        })
    }
}

impl SearchState {
    pub(crate) fn options(&self) -> katana_language_editor::search::SearchOptions {
        katana_language_editor::search::SearchOptions::new(
            katana_language_editor::search::SearchScope::MarkdownText,
        )
        .with_case_sensitive(self.case_sensitive)
        .with_whole_word(self.whole_word)
        .with_regex(self.regex)
    }

    pub(crate) fn presentation(
        &self,
        result_count: Option<usize>,
        active_index: Option<usize>,
        read_only: bool,
        query_focus_request: Option<TextSurfaceFocusRequest>,
    ) -> EguiTextCommandSurfaceSearchPresentation {
        EguiTextCommandSurfaceSearchPresentation {
            state_id: "kle.search".into(),
            label: "Search and replace".into(),
            navigation_focus_scope: SearchNavigationFocusScope::AnyTextInputFocused,
            query_focus_request,
            value: CommandChromeSearchPresentation {
                query: self.query.clone(),
                options: SearchOptions {
                    match_case: self.case_sensitive,
                    whole_word: self.whole_word,
                    use_regex: self.regex,
                },
                result_count,
                active_index,
                replace_mode: ReplaceMode::Visible,
                replace_value: self.replacement.clone(),
                strings: strings(self.validation_error.as_deref()),
                capabilities: self.capabilities(read_only, result_count, active_index),
                icons: SearchControlIcons::default(),
            },
        }
    }

    fn capabilities(
        &self,
        read_only: bool,
        result_count: Option<usize>,
        active_index: Option<usize>,
    ) -> SearchControlCapabilities {
        let mut capabilities = SearchControlCapabilities::all_available();
        if read_only {
            capabilities.replace = CommandChromeCapability::unavailable("Read-only document");
        }
        if self.validation_error.is_some() {
            capabilities.replace =
                CommandChromeCapability::unavailable("Invalid search expression");
            capabilities.navigation =
                CommandChromeCapability::unavailable("Invalid search expression");
        }
        if capabilities.replace.is_available()
            && !result_count
                .zip(active_index)
                .is_some_and(|(count, index)| index < count)
        {
            let reason = match result_count {
                None => "Search results unavailable",
                Some(0) => "No matches",
                Some(_) => "No active search match",
            };
            capabilities.replace = CommandChromeCapability::unavailable(reason);
        }
        capabilities
    }
}

#[cfg(test)]
mod capability_tests;

impl State {
    pub(crate) fn refresh_search(&mut self) -> Result<(), HostError> {
        self.search_navigation
            .observe_content(self.snapshot.revision());
        self.search_navigation.clear();
        if let Some(search) = &self.search {
            match SearchEngine::search(self.snapshot(), &search.query, search.options()) {
                Ok(results) => self.accept_search_results(results),
                Err(SearchError::Regex(error)) => self.reject_search_query(error.to_string()),
                Err(error) => Err(HostError::Search(error)),
            }?;
        }
        Ok(())
    }

    fn accept_search_results(&mut self, results: SearchResults) -> Result<(), HostError> {
        self.active_match = (!results.matches().is_empty()).then_some(0);
        self.search_results = Some(results);
        if let Some(search) = &mut self.search {
            search.validation_error = None;
        }
        Ok(())
    }

    fn reject_search_query(&mut self, error: String) -> Result<(), HostError> {
        self.active_match = None;
        self.search_results = None;
        if let Some(search) = &mut self.search {
            search.validation_error = Some(error);
        }
        Ok(())
    }
}

fn strings(validation_error: Option<&str>) -> SearchControlStrings {
    let text = |visible: &str, name: &str| CommandChromeText::new(visible, name, name);
    SearchControlStrings {
        strip: text("Search", "Search"),
        query: text("Find", "Find"),
        replace: text("Replace", "Replace with"),
        match_case: text("Aa", "Match case"),
        whole_word: text("W", "Whole word"),
        use_regex: text(".*", "Regular expression"),
        previous: text("↑", "Previous match"),
        next: text("↓", "Next match"),
        replace_one: text("Replace", "Replace current match"),
        replace_all: text("All", "Replace all matches"),
        close: text("×", "Close search"),
        result_summary: SearchResultSummaryTemplate {
            empty: validation_error.map_or_else(String::new, str::to_owned),
            zero_results: "0 matches".into(),
            single_result: "1 match".into(),
            indexed_result: "{active} of {count}".into(),
            count_results: "{count} matches".into(),
        },
    }
}
