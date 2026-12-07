use super::{RawDebugError, StorybookForwardError};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceRootEventChildClass, EguiTextCommandSurfaceRootEventDispatchReceipt,
    EguiTextCommandSurfaceRootEventTransport, KucRootEventBatchForwarder,
};

#[path = "root_dispatch_evidence/callbacks.rs"]
mod callbacks;
#[path = "root_dispatch_evidence/dispatcher.rs"]
mod dispatcher;

#[cfg(test)]
#[path = "root_dispatch_evidence/freshness_tests.rs"]
mod freshness_tests;

#[derive(Debug)]
pub(crate) enum StorybookDispatchEvidenceError {
    MissingDispatchReceipt,
    CallbackTraceMismatch {
        declared: Vec<(EguiTextCommandSurfaceRootEventChildClass, usize)>,
        observed: Vec<(EguiTextCommandSurfaceRootEventChildClass, usize)>,
    },
}

impl std::fmt::Display for StorybookDispatchEvidenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingDispatchReceipt => {
                f.write_str("generic KUC dispatch receipt was not retained")
            }
            Self::CallbackTraceMismatch { declared, observed } => write!(
                f,
                "KUC callback trace mismatch: declared={declared:?}, observed={observed:?}"
            ),
        }
    }
}

impl std::error::Error for StorybookDispatchEvidenceError {}

#[derive(Debug, Default)]
pub(crate) struct StorybookGenericRootForwarder {
    dispatch_receipt: Option<EguiTextCommandSurfaceRootEventDispatchReceipt>,
    class_dispatch_records: Vec<(EguiTextCommandSurfaceRootEventChildClass, usize)>,
    global_action_events:
        ::std::vec::Vec<katana_ui_core::egui::text_command_surface::KucGlobalActionEvent>,
    callbacks: crate::root_runtime::root_dispatch_evidence::callbacks::CallbackTrace,
}

#[derive(Debug)]
pub(crate) struct StorybookDispatchEvidence {
    dispatch_receipt: EguiTextCommandSurfaceRootEventDispatchReceipt,
    class_dispatch_records: Vec<(EguiTextCommandSurfaceRootEventChildClass, usize)>,
    global_action_events:
        ::std::vec::Vec<katana_ui_core::egui::text_command_surface::KucGlobalActionEvent>,
}

impl StorybookDispatchEvidence {
    pub(crate) fn dispatch_receipt(&self) -> &EguiTextCommandSurfaceRootEventDispatchReceipt {
        &self.dispatch_receipt
    }

    pub(crate) fn class_dispatch_records(
        &self,
    ) -> &[(EguiTextCommandSurfaceRootEventChildClass, usize)] {
        &self.class_dispatch_records
    }

    pub(crate) fn global_action_events(
        &self,
    ) -> &[katana_ui_core::egui::text_command_surface::KucGlobalActionEvent] {
        &self.global_action_events
    }
}

impl StorybookGenericRootForwarder {
    pub(crate) fn into_evidence(
        self,
    ) -> Result<StorybookDispatchEvidence, StorybookDispatchEvidenceError> {
        let dispatch_receipt = self
            .dispatch_receipt
            .ok_or(StorybookDispatchEvidenceError::MissingDispatchReceipt)?;
        let class_dispatch_records = self.callbacks.reconcile(&self.class_dispatch_records)?;
        Ok(StorybookDispatchEvidence {
            dispatch_receipt,
            class_dispatch_records,
            global_action_events: self.global_action_events,
        })
    }

    fn retain_closed_class_dispatches(
        &mut self,
        receipt: EguiTextCommandSurfaceRootEventDispatchReceipt,
    ) {
        self.class_dispatch_records = receipt
            .class_dispatches()
            .iter()
            .map(|record| (record.child_class, record.event_count))
            .collect();
    }
}

impl KucRootEventBatchForwarder for StorybookGenericRootForwarder {
    type Error = StorybookForwardError;

    fn forward_root_event_batch(
        &mut self,
        transport: EguiTextCommandSurfaceRootEventTransport,
    ) -> Result<(), Self::Error> {
        self.dispatch_receipt = None;
        self.class_dispatch_records.clear();
        self.global_action_events.clear();
        self.callbacks.clear();
        let receipt = transport.dispatch_once(self).map_err(RawDebugError::new)?;
        self.retain_closed_class_dispatches(receipt);
        self.dispatch_receipt = Some(receipt);
        Ok(())
    }
}
