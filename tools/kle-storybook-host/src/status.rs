use katana_ui_core::molecule::{
    StatusBar, StatusBarMode, StatusBarSegment, StatusBarSegmentAlignment,
};

pub(crate) struct StatusProjection;

impl StatusProjection {
    pub(crate) fn for_document(dirty: bool, error: Option<&str>) -> StatusBar {
        let saved_label = if dirty {
            "Unsaved changes"
        } else {
            "Unmodified"
        };
        let message = error.unwrap_or("Ready");
        StatusBar::new("Document status")
            .mode(StatusBarMode::MultiSegment)
            .segment(
                StatusBarSegment::new("message", message)
                    .accessibility_label(format!("Status message: {message}"))
                    .alignment(StatusBarSegmentAlignment::Leading),
            )
            .segment(
                StatusBarSegment::new("saved-state", saved_label)
                    .accessibility_label(saved_label)
                    .alignment(StatusBarSegmentAlignment::Trailing),
            )
    }
}
