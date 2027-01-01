use crate::HistoryObservation;

pub(crate) struct NotificationIdleOrigin;

pub(crate) enum ObservationMode {
    NoObservation,
    CompletePair(HistoryObservation),
    NotificationIdle(HistoryObservation, NotificationIdleOrigin),
}

impl ObservationMode {
    pub(crate) fn complete_pair(observation: HistoryObservation) -> Self {
        Self::CompletePair(observation)
    }

    pub(crate) fn notification_idle(observation: HistoryObservation) -> Self {
        Self::NotificationIdle(observation, NotificationIdleOrigin)
    }

    pub(crate) fn observation(&self) -> Option<&HistoryObservation> {
        match self {
            Self::NoObservation => None,
            Self::CompletePair(observation) | Self::NotificationIdle(observation, _) => {
                Some(observation)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BatchOrigin {
    #[cfg(test)]
    Direct,
    UiRoot,
}

pub(crate) struct BatchOptions {
    pub(crate) image_settings: Option<serde_json::Value>,
    pub(crate) format_settings: Option<crate::FormatSettings>,
    pub(crate) observation: ObservationMode,
    pub(crate) global_operation: Option<crate::global_operation::GlobalOperationRequest>,
    origin: BatchOrigin,
}

impl BatchOptions {
    #[cfg(test)]
    pub(crate) fn new(
        image_settings: Option<serde_json::Value>,
        observation: Option<HistoryObservation>,
    ) -> Self {
        Self {
            image_settings,
            format_settings: None,
            observation: observation
                .map(ObservationMode::complete_pair)
                .unwrap_or(ObservationMode::NoObservation),
            global_operation: None,
            origin: BatchOrigin::Direct,
        }
    }

    pub(crate) fn for_ui_root(
        image_settings: Option<serde_json::Value>,
        observation: ObservationMode,
    ) -> Self {
        Self {
            image_settings,
            format_settings: None,
            observation,
            global_operation: None,
            origin: BatchOrigin::UiRoot,
        }
    }

    pub(super) fn is_ui_root(&self) -> bool {
        self.origin == BatchOrigin::UiRoot
    }

    pub(crate) fn with_format_settings(mut self, settings: crate::FormatSettings) -> Self {
        self.format_settings = Some(settings);
        self
    }

    pub(crate) fn with_global_operation(
        mut self,
        request: crate::global_operation::GlobalOperationRequest,
    ) -> Self {
        self.global_operation = Some(request);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{BatchOptions, ObservationMode};

    #[test]
    fn general_constructor_is_direct() {
        assert!(!BatchOptions::new(None, None).is_ui_root());
    }

    #[test]
    fn ui_root_constructor_is_explicitly_constrained() {
        assert!(BatchOptions::for_ui_root(None, ObservationMode::NoObservation).is_ui_root());
    }
}
