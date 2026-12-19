use crate::host::HostError;
use katana_ui_core::text_surface::{
    TextSurfaceScrollAlignment, TextSurfaceScrollRequest, TextSurfaceScrollTarget,
};

mod binding;
pub(crate) mod delivery;
mod gutter;
mod lifecycle;
mod recovery;
mod token;
pub(crate) use binding::ScrollBinding;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScrollSource {
    Search,
    LogicalRow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Issuance {
    edit_revision: u64,
    projection_revision: u64,
    binding: ScrollBinding,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct SearchNavigationState {
    sequence: u64,
    pending: Option<TextSurfaceScrollRequest>,
    source: Option<ScrollSource>,
    issued: Option<Issuance>,
    terminal: Option<katana_ui_core::text_surface::TextSurfaceScrollRequestResult>,
    content_revision: Option<u64>,
    binding: ScrollBinding,
    journal: delivery::Journal,
}

impl SearchNavigationState {
    pub(crate) fn activate(&mut self, range: &std::ops::Range<usize>) -> Result<(), HostError> {
        self.replace(
            TextSurfaceScrollTarget::ByteRange {
                byte_start: range.start,
                byte_end: range.end,
            },
            TextSurfaceScrollAlignment::Nearest,
            ScrollSource::Search,
        )?;
        self.issued = Some(self.issuance(self.content_revision.unwrap_or(0), 0));
        Ok(())
    }

    pub(crate) fn activate_at(
        &mut self,
        range: &std::ops::Range<usize>,
        edit_revision: u64,
        projection_revision: u64,
    ) -> Result<(), HostError> {
        self.activate(range)?;
        self.issued = Some(self.issuance(edit_revision, projection_revision));
        Ok(())
    }

    fn replace(
        &mut self,
        target: TextSurfaceScrollTarget,
        alignment: TextSurfaceScrollAlignment,
        source: ScrollSource,
    ) -> Result<(), HostError> {
        let sequence = self
            .sequence
            .checked_add(1)
            .ok_or(HostError::SearchNavigationOverflow)?;
        let token = token::next()?;
        let request = TextSurfaceScrollRequest::new(token, target, alignment);
        self.sequence = sequence;
        self.pending = Some(request);
        self.source = Some(source);
        self.issued = None;
        self.terminal = None;
        Ok(())
    }

    pub(crate) fn clear(&mut self) {
        if self.source == Some(ScrollSource::Search) {
            self.clear_pending();
        }
    }

    fn clear_pending(&mut self) {
        self.pending = None;
        self.source = None;
        self.issued = None;
    }

    pub(crate) fn pending(&self) -> Option<TextSurfaceScrollRequest> {
        self.pending.clone()
    }

    pub(crate) fn pending_for(
        &self,
        revision: u64,
        delivery_projection: u64,
    ) -> Option<TextSurfaceScrollRequest> {
        if self.issued.as_ref().is_some_and(|issued| {
            issued.edit_revision != revision || issued.projection_revision > delivery_projection
        }) {
            return None;
        }
        self.pending()
    }

    pub(crate) fn observe_content(&mut self, revision: u64) {
        if self
            .content_revision
            .is_some_and(|previous| previous != revision)
        {
            self.clear_pending();
            self.terminal = None;
        }
        self.content_revision = Some(revision);
    }
}

#[cfg(test)]
#[path = "search_navigation_tests.rs"]
mod tests;

#[cfg(test)]
mod candidate_tests;

#[cfg(test)]
#[path = "search_navigation/rendered_root_tests.rs"]
pub(crate) mod rendered_root_tests;

#[cfg(test)]
pub(crate) mod contract_tests;
