use super::SearchNavigationState;
use katana_ui_core::text_surface::{TextSurfaceEvent, TextSurfaceScrollRequestResult};

impl SearchNavigationState {
    pub(crate) fn settle(&mut self, event: &TextSurfaceEvent) {
        let result = match event {
            TextSurfaceEvent::ScrollRequestAcknowledged(value) => {
                TextSurfaceScrollRequestResult::Acknowledged(value.clone())
            }
            TextSurfaceEvent::ScrollRequestRejected { token, reason } => {
                TextSurfaceScrollRequestResult::Rejected {
                    token: token.clone(),
                    reason: *reason,
                }
            }
            _ => return,
        };
        let token = match &result {
            TextSurfaceScrollRequestResult::Acknowledged(value) => &value.token,
            TextSurfaceScrollRequestResult::Rejected { token, .. } => token,
        };
        if self.terminal.as_ref() == Some(&result) {
            return;
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|request| request.token == *token)
        {
            self.terminal = Some(result);
            self.clear_pending();
        }
    }
}
