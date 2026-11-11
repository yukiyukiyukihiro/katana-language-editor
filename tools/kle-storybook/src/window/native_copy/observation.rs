use super::TestResult;
use crate::host_types::{StorybookHost, StorybookRootFrame};
use crate::root_runtime::{AppDomainError, StorybookProjection};
use katana_language_editor_egui::{KucRootBindingReceipt, UnforwardedKucFrame};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucInteractionLocator,
};
use std::{cell::RefCell, path::Path, rc::Rc};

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

    fn show_current_unforwarded(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<UnforwardedKucFrame, AppDomainError> {
        self.inner.show_current_unforwarded(ui)
    }

    fn forward_unforwarded(
        &mut self,
        frame: UnforwardedKucFrame,
    ) -> Result<(EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt), AppDomainError> {
        let (closed, receipt) = self.inner.forward_unforwarded(frame)?;
        self.receipts.0.borrow_mut().push(receipt.clone());
        Ok((closed, receipt))
    }
    fn show_interactive_with_closed_frame(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(EguiTextCommandSurfaceHostRootFrame),
    ) -> Result<KucRootBindingReceipt, AppDomainError> {
        let receipt = self
            .inner
            .show_interactive_with_closed_frame(ui, callback)?;
        self.receipts.0.borrow_mut().push(receipt.clone());
        Ok(receipt)
    }

    fn show_interactive_with_locator(
        &mut self,
        ui: &mut egui::Ui,
        callback: &mut dyn FnMut(&KucInteractionLocator),
    ) -> Result<KucRootBindingReceipt, AppDomainError> {
        let receipt = self.inner.show_interactive_with_locator(ui, callback)?;
        self.receipts.0.borrow_mut().push(receipt.clone());
        Ok(receipt)
    }

    fn show_interactive(
        &mut self,
        ui: &mut egui::Ui,
    ) -> Result<KucRootBindingReceipt, AppDomainError> {
        let receipt = self.inner.show_interactive(ui)?;
        self.receipts.0.borrow_mut().push(receipt.clone());
        Ok(receipt)
    }

    fn show_write_artifact_and_forward_once(
        &mut self,
        ui: &mut egui::Ui,
        output_dir: &Path,
        stage_id: &str,
        callback: &mut dyn FnMut(&KucInteractionLocator),
    ) -> Result<StorybookRootFrame, AppDomainError> {
        self.inner
            .show_write_artifact_and_forward_once(ui, output_dir, stage_id, callback)
    }
}

#[test]
fn owned_frame_observer_preserves_native_receipt_observation_once() -> TestResult {
    let host = StorybookHost::for_scenario(
        katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceScenarioId::WorkspaceTabs,
    )?;
    let (mut host, observations) = Observations::install(host);
    let context = egui::Context::default();
    let mut identities = Vec::new();
    let mut result = None;
    let output = context.run_ui(crate::functional_run::FunctionalRunState::input(), |ui| {
        result = Some(host.show_interactive_with_closed_frame(ui, &mut |frame| {
            identities.push(frame.record().identity().to_owned());
        }));
    });
    output.drop_without_applying_deltas();
    let receipt = result.ok_or("native observation did not render")??;
    let observed = observations.take()?;
    assert_eq!(identities, vec![receipt.root_identity().to_owned()]);
    assert_eq!(observed.len(), 1);
    assert_eq!(observed[0].root_identity(), receipt.root_identity());
    assert!(observed[0].consumed_once());
    Ok(())
}
