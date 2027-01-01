use crate::host::{HostError, State};
use katana_language_editor::search::SearchError;
use katana_ui_core::{
    egui::{
        text_command_surface::TextCommandSurfaceStyle, text_surface::TextSurfaceAnnotationPaint,
    },
    text_selection::UiTextSelectionRange,
    text_surface::{TextSurfaceAnnotation, TextSurfaceAnnotationStyle},
};

pub(crate) const MATCH_ROLE: &str = "kle.search.match";
pub(crate) const ACTIVE_ROLE: &str = "kle.search.active";

pub(crate) struct SearchDecorations {
    pub(crate) annotations: Vec<TextSurfaceAnnotation>,
    pub(crate) paints: Vec<TextSurfaceAnnotationPaint>,
}

impl SearchDecorations {
    pub(crate) fn for_state(state: &State) -> Result<Self, HostError> {
        if !state.search_visible {
            return Ok(Self::empty());
        }
        let Some(results) = Self::results(state)? else {
            return Ok(Self::empty());
        };
        if results.revision() != state.snapshot().revision() {
            return Err(HostError::Search(SearchError::StaleResults));
        }
        let matches = results.matches();
        if matches.is_empty() {
            return Ok(Self::empty());
        }
        let annotations = Self::annotations(state, matches)?;
        let style = TextCommandSurfaceStyle::standard()
            .map_err(|error| HostError::Projection(format!("{error:?}")))?;
        Ok(Self {
            annotations,
            paints: vec![
                TextSurfaceAnnotationPaint::new(MATCH_ROLE, style.text_paint.selection_rgba),
                TextSurfaceAnnotationPaint::new(ACTIVE_ROLE, style.search.active_control_rgba),
            ],
        })
    }

    fn results(
        state: &State,
    ) -> Result<Option<&katana_language_editor::search::SearchResults>, HostError> {
        match state.search_results.as_ref() {
            Some(results) => Ok(Some(results)),
            None if state
                .search
                .as_ref()
                .is_some_and(|search| search.validation_error.is_some()) =>
            {
                Ok(None)
            }
            None => Err(HostError::MissingSearchResults),
        }
    }

    fn annotations(
        state: &State,
        matches: &[katana_language_editor::search::SearchMatch],
    ) -> Result<Vec<TextSurfaceAnnotation>, HostError> {
        let active_index = state.active_match.ok_or(HostError::NoActiveSearchMatch)?;
        if active_index >= matches.len() {
            return Err(HostError::Search(SearchError::InvalidMatchIndex(
                active_index,
            )));
        }
        let mut annotations = Vec::with_capacity(matches.len());
        for (index, found) in matches.iter().enumerate() {
            let active = active_index == index;
            annotations.push(Self::annotation(
                index,
                found,
                active,
                state.snapshot().text(),
            )?);
        }
        Ok(annotations)
    }

    fn annotation(
        index: usize,
        found: &katana_language_editor::search::SearchMatch,
        active: bool,
        text: &str,
    ) -> Result<TextSurfaceAnnotation, HostError> {
        if found.range.start > found.range.end || found.range.end > text.len() {
            return Err(HostError::Search(SearchError::InvalidMatchRange));
        }
        if !text.is_char_boundary(found.range.start) || !text.is_char_boundary(found.range.end) {
            return Err(HostError::Search(SearchError::InvalidMatchRange));
        }
        Ok(TextSurfaceAnnotation::new(
            format!("kle.search.annotation.{index}"),
            UiTextSelectionRange::new(found.range.start, found.range.end),
            if active { ACTIVE_ROLE } else { MATCH_ROLE },
            TextSurfaceAnnotationStyle::Fill,
        )
        .priority(i32::from(active)))
    }

    fn empty() -> Self {
        Self {
            annotations: Vec::new(),
            paints: Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "search_decorations_tests.rs"]
mod tests;
