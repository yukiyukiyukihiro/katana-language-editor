use crate::HistoryObservation;

pub(crate) struct BatchOptions {
    pub(crate) image_settings: Option<serde_json::Value>,
    pub(crate) format_settings: Option<crate::FormatSettings>,
    pub(crate) observation: Option<HistoryObservation>,
    pub(crate) global_operation: Option<crate::global_operation::GlobalOperationRequest>,
}

impl BatchOptions {
    pub(crate) fn new(
        image_settings: Option<serde_json::Value>,
        observation: Option<HistoryObservation>,
    ) -> Self {
        Self {
            image_settings,
            format_settings: None,
            observation,
            global_operation: None,
        }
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
