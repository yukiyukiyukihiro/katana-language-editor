use crate::host::{HostError, State};
use katana_language_editor::search::SearchEngine;
use katana_ui_core::molecule::{
    command_chrome::CommandChromeSearchEvent,
    structured::{
        SearchControlStripEvent as Strip, SearchNavigationDirection as Direction,
        SearchOptionKind as OptionKind, SearchReplaceScope as Scope,
    },
};

type NavigationTarget = (Option<usize>, Option<std::ops::Range<usize>>);

pub(crate) struct SearchEventHandler;

impl SearchEventHandler {
    pub(crate) fn open(state: &mut State) -> Result<(), HostError> {
        let search = state.search.get_or_insert_with(Default::default);
        search.request_query_focus()?;
        state.search_visible = true;
        state.refresh_search()
    }

    fn close(state: &mut State) {
        state.search_visible = false;
        state.search_navigation.clear();
        state.search_results = None;
        state.active_match = None;
    }

    pub(crate) fn toggle(state: &mut State) -> Result<(), HostError> {
        if state.search_visible {
            Self::close(state);
            Ok(())
        } else {
            Self::open(state)
        }
    }

    pub(crate) fn apply_events(
        state: &mut State,
        events: &[CommandChromeSearchEvent],
    ) -> Result<(), HostError> {
        for event in events {
            Self::apply_event(state, event)?;
        }
        Ok(())
    }

    fn apply_event(state: &mut State, event: &CommandChromeSearchEvent) -> Result<(), HostError> {
        match event {
            CommandChromeSearchEvent::Strip { event } => Self::apply_strip(state, event),
            CommandChromeSearchEvent::CloseRequested => {
                Self::close(state);
                Ok(())
            }
        }
    }

    fn apply_strip(state: &mut State, event: &Strip) -> Result<(), HostError> {
        match event {
            Strip::SearchQueryChanged(value) => Self::query_changed(state, value),
            Strip::SearchOptionChanged { option, enabled } => {
                Self::option_changed(state, *option, *enabled)
            }
            Strip::SearchNavigationRequested { direction } => Self::navigate(state, *direction),
            Strip::ReplaceValueChanged(value) => Self::replace_value(state, value),
            Strip::ReplaceRequested { scope, value } => Self::replace(state, *scope, value),
            Strip::ReplaceModeChanged(_) | Strip::SearchResultPositionChanged { .. } => Ok(()),
        }
    }

    fn query_changed(state: &mut State, value: &str) -> Result<(), HostError> {
        state.search.get_or_insert_with(Default::default).query = value.to_owned();
        state.active_match = None;
        state.search_navigation.clear();
        state.refresh_search()
    }

    fn option_changed(
        state: &mut State,
        option: OptionKind,
        enabled: bool,
    ) -> Result<(), HostError> {
        let search = state.search.get_or_insert_with(Default::default);
        match option {
            OptionKind::MatchCase => search.case_sensitive = enabled,
            OptionKind::WholeWord => search.whole_word = enabled,
            OptionKind::UseRegex => search.regex = enabled,
        }
        state.active_match = None;
        state.search_navigation.clear();
        state.refresh_search()
    }

    fn navigate(state: &mut State, direction: Direction) -> Result<(), HostError> {
        if state.search_results.is_none() {
            if state
                .search
                .as_ref()
                .is_some_and(|search| search.validation_error.is_some())
            {
                state.search_navigation.clear();
                return Ok(());
            }
            return Err(HostError::MissingSearchResults);
        }
        let (active, range) = Self::navigation_target(state, direction)?;
        if let Some(range) = range {
            state.search_navigation.activate_at(
                &range,
                state.snapshot.revision(),
                state.latest_projection_revision,
            )?;
        } else {
            state.search_navigation.clear();
        }
        state.active_match = active;
        Ok(())
    }

    fn navigation_target(
        state: &State,
        direction: Direction,
    ) -> Result<NavigationTarget, HostError> {
        let results = state
            .search_results
            .as_ref()
            .ok_or(HostError::MissingSearchResults)?;
        Self::validate_revision(state, results)?;
        let active = Self::active_result(state, results, direction)?;
        Ok((active, Self::active_range(results, active)?.cloned()))
    }

    fn validate_revision(
        state: &State,
        results: &katana_language_editor::search::SearchResults,
    ) -> Result<(), HostError> {
        if results.revision() != state.snapshot().revision() {
            return Err(HostError::Search(
                katana_language_editor::search::SearchError::StaleResults,
            ));
        }
        Ok(())
    }

    fn active_result(
        state: &State,
        results: &katana_language_editor::search::SearchResults,
        direction: Direction,
    ) -> Result<Option<usize>, HostError> {
        match direction {
            Direction::Next => results.next(state.active_match),
            Direction::Previous => results.previous(state.active_match),
        }
        .map_err(HostError::from)
    }

    fn active_range(
        results: &katana_language_editor::search::SearchResults,
        active: Option<usize>,
    ) -> Result<Option<&std::ops::Range<usize>>, HostError> {
        active
            .map(|index| {
                results
                    .matches()
                    .get(index)
                    .map(|item| &item.range)
                    .ok_or(HostError::Search(
                        katana_language_editor::search::SearchError::InvalidMatchIndex(index),
                    ))
            })
            .transpose()
    }

    fn replace_value(state: &mut State, value: &str) -> Result<(), HostError> {
        state
            .search
            .get_or_insert_with(Default::default)
            .replacement = value.to_owned();
        Ok(())
    }

    fn replace(state: &mut State, scope: Scope, value: &str) -> Result<(), HostError> {
        let results = state
            .search_results
            .as_ref()
            .ok_or(HostError::MissingSearchResults)?
            .clone();
        let transaction = match scope {
            Scope::One => SearchEngine::replace_current(
                state.snapshot(),
                &results,
                state.active_match.ok_or(HostError::NoActiveSearchMatch)?,
                value,
            )?,
            Scope::All => SearchEngine::replace_all(state.snapshot(), &results, value)?,
        };
        state.apply_transaction(transaction)
    }
}
