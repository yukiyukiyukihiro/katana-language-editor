use super::TestResult;
use crate::host_types::StorybookHost;
use crate::root_runtime::{AppDomainError, FinishedRoot, RootPass, StorybookProjection};
use katana_language_editor_egui::KucRootBindingReceipt;
use std::{cell::RefCell, rc::Rc};

#[derive(Clone, Default)]
pub(super) struct Observations(Rc<RefCell<Vec<KucRootBindingReceipt>>>);

struct ObservedProjection {
    inner: Box<dyn StorybookProjection>,
    receipts: Observations,
}

impl Observations {
    pub(super) fn install(mut host: StorybookHost) -> (StorybookHost, Self) {
        let receipts = Self::default();
        let inner = host.projection;
        host.projection = Box::new(ObservedProjection {
            inner,
            receipts: receipts.clone(),
        });
        (host, receipts)
    }

    pub(super) fn take(&self) -> TestResult<Vec<KucRootBindingReceipt>> {
        Ok(std::mem::take(&mut *self.0.try_borrow_mut()?))
    }
}

impl StorybookProjection for ObservedProjection {
    fn prepared_activity(&self) -> bool {
        self.inner.prepared_activity()
    }

    fn prepare_unforwarded(&mut self) -> Result<(), AppDomainError> {
        self.inner.prepare_unforwarded()
    }

    fn show_current_unforwarded(&mut self, ui: &mut egui::Ui) -> Result<RootPass, AppDomainError> {
        self.inner.show_current_unforwarded(ui)
    }

    fn forward_unforwarded(&mut self, frame: RootPass) -> Result<FinishedRoot, AppDomainError> {
        let finished = self.inner.forward_unforwarded(frame)?;
        self.receipts.0.borrow_mut().push(finished.receipt.clone());
        Ok(finished)
    }

    fn cancel_unforwarded(&mut self) {
        self.inner.cancel_unforwarded();
    }
}

#[test]
fn owned_frame_observer_preserves_native_receipt_observation_once() -> TestResult {
    let host = StorybookHost::for_scenario(
        katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioId::WorkspaceTabs,
    )?;
    let (mut host, observations) = Observations::install(host);
    let context = egui::Context::default();
    let (root, _) = host.run_captured(
        &context,
        crate::functional_run::FunctionalRunState::input(),
        false,
        None,
    )?;
    let identities = vec![root.closed.record().identity().to_owned()];
    let receipt = root.receipt;
    let observed = observations.take()?;
    assert_eq!(identities, vec![receipt.root_identity().to_owned()]);
    assert_eq!(observed.len(), 1);
    assert_eq!(observed[0].root_identity(), receipt.root_identity());
    assert!(observed[0].consumed_once());
    Ok(())
}
