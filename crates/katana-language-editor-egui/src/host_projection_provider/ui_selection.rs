use super::{HostProjectionBinding, HostProjectionProvider, HostProjectionProviderError};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceRootFactoryError,
    KucUiSelectionObservation, KucUiSelectionRestoreError, KucUiSelectionRestoreRequest,
};
use std::rc::Rc;

#[derive(Debug)]
/// 本文投影の失敗とKUCの選択復元拒否を区別する。
pub enum HostUiSelectionRestoreError<ProviderError> {
    Provider(HostProjectionProviderError<ProviderError>),
    Synchronize(EguiTextCommandSurfaceRootFactoryError),
    Restore(KucUiSelectionRestoreError),
}

/// UI選択復元のため、同期済みのrootを一度だけ借用する準備ガード。
///
/// 準備自体はsnapshotを検証せず、host commitやI/Oの認可にもならない。
///
/// ```compile_fail
/// use katana_language_editor::HostProjectionProvider;
/// use katana_language_editor_egui::HostProjectionBinding;
/// use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
/// fn reuse<P: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>>(
///     binding: &mut HostProjectionBinding<P>,
///     request: &katana_ui_core::egui::text_command_surface::KucUiSelectionRestoreRequest,
/// ) {
///     if let Ok(prepared) = binding.prepare_ui_selection_restore() {
///         let _ = prepared.restore_once(request);
///         let _ = prepared.restore_once(request);
///     }
/// }
/// ```
///
/// ```compile_fail
/// use katana_language_editor::HostProjectionProvider;
/// use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
/// use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
/// fn borrow_again<P: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>>(
///     editor: &mut EguiTextCommandSurfaceEditor<P>,
/// ) {
///     if let Ok(prepared) = editor.prepare_ui_selection_restore() {
///         let _ = editor.prepare_ui_selection_restore();
///         drop(prepared);
///     }
/// }
/// ```
///
/// ```compile_fail
/// use katana_language_editor::HostProjectionProvider;
/// use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
/// use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
/// use std::rc::Rc;
/// fn reborrow_while_receipt_is_used<P: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>>(
///     editor: &mut EguiTextCommandSurfaceEditor<P>,
///     request: Rc<katana_ui_core::egui::text_command_surface::KucUiSelectionRestoreRequest>,
/// ) {
///     if let Ok(prepared) = editor.prepare_ui_selection_restore() {
///         if let Ok(receipt) = prepared.restore_owned_once(Rc::clone(&request)) {
///             let _ = editor.prepare_ui_selection_restore();
///             let _ = receipt.matches_request(&request);
///         }
///     }
/// }
/// ```
///
/// ```compile_fail
/// use katana_language_editor::HostProjectionProvider;
/// use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, RestoredUiSelection};
/// use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;
/// use std::rc::Rc;
/// fn consume(_: RestoredUiSelection<'_>) {}
/// fn consume_twice<P: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>>(
///     editor: &mut EguiTextCommandSurfaceEditor<P>,
///     request: Rc<katana_ui_core::egui::text_command_surface::KucUiSelectionRestoreRequest>,
/// ) {
///     if let Ok(prepared) = editor.prepare_ui_selection_restore() {
///         if let Ok(receipt) = prepared.restore_owned_once(request) {
///             consume(receipt);
///             consume(receipt);
///         }
///     }
/// }
/// ```
pub struct PreparedUiSelectionRestore<'a> {
    binding: &'a mut crate::kuc_root_binding::KucRootBinding,
}

/// KUCの真正復元後に限り保持できる、要求所有者とroot借用のreceipt。
///
/// 文書commitや外部I/Oの認可を表さず、要求Rcの同一性照合だけを担う。
///
/// ```no_run
/// use katana_language_editor::HostProjectionProvider;
/// use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
/// use katana_ui_core::egui::text_command_surface::{
///     EguiTextCommandSurfaceHostProjectionLease, KucUiSelectionRestoreRequest,
/// };
/// use std::rc::Rc;
/// fn restore_then_release<P: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>>(
///     editor: &mut EguiTextCommandSurfaceEditor<P>,
///     request: Rc<KucUiSelectionRestoreRequest>,
/// ) {
///     if let Ok(prepared) = editor.prepare_ui_selection_restore() {
///         if let Ok(receipt) = prepared.restore_owned_once(Rc::clone(&request)) {
///             assert!(receipt.matches_request(&request));
///             drop(receipt);
///         }
///     }
///     let _ = editor.prepare_ui_selection_restore();
/// }
/// ```
pub struct RestoredUiSelection<'a> {
    _binding: &'a mut crate::kuc_root_binding::KucRootBinding,
    request: Rc<KucUiSelectionRestoreRequest>,
}

impl RestoredUiSelection<'_> {
    #[must_use]
    pub fn matches_request(&self, request: &Rc<KucUiSelectionRestoreRequest>) -> bool {
        Rc::ptr_eq(&self.request, request)
    }
}

impl<'a> RestoredUiSelection<'a> {
    fn new(
        binding: &'a mut crate::kuc_root_binding::KucRootBinding,
        request: Rc<KucUiSelectionRestoreRequest>,
    ) -> Self {
        Self {
            _binding: binding,
            request,
        }
    }
}

impl<'a> PreparedUiSelectionRestore<'a> {
    pub fn restore_once(
        self,
        request: &KucUiSelectionRestoreRequest,
    ) -> Result<(), KucUiSelectionRestoreError> {
        self.binding.restore_ui_selection_once(request)
    }

    pub fn restore_owned_once(
        self,
        request: Rc<KucUiSelectionRestoreRequest>,
    ) -> Result<RestoredUiSelection<'a>, KucUiSelectionRestoreError> {
        self.binding.restore_ui_selection_once(&request)?;
        Ok(RestoredUiSelection::new(self.binding, request))
    }
}

impl<Provider> HostProjectionBinding<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub fn ui_selection_before_input(&self) -> KucUiSelectionObservation {
        self.binding.ui_selection_before_input()
    }

    /// hostが先に本文を復元した後、その投影を同期して選択だけを復元する。
    pub fn restore_ui_selection_once(
        &mut self,
        request: &KucUiSelectionRestoreRequest,
    ) -> Result<(), HostUiSelectionRestoreError<Provider::Error>> {
        self.prepare_ui_selection_restore()?
            .restore_once(request)
            .map_err(HostUiSelectionRestoreError::Restore)
    }

    pub fn prepare_ui_selection_restore(
        &mut self,
    ) -> Result<PreparedUiSelectionRestore<'_>, HostUiSelectionRestoreError<Provider::Error>> {
        let lease = self
            .provider
            .synchronize_lease()
            .map_err(HostUiSelectionRestoreError::Provider)?;
        self.binding
            .synchronize_for_ui_restore(lease)
            .map_err(HostUiSelectionRestoreError::Synchronize)?;
        Ok(PreparedUiSelectionRestore {
            binding: &mut self.binding,
        })
    }

    /// source所有者が保持するleaseで同期し、commit認可なしの復元準備だけを返す。
    pub fn prepare_ui_selection_restore_with_lease(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Result<PreparedUiSelectionRestore<'_>, EguiTextCommandSurfaceRootFactoryError> {
        self.binding.synchronize_for_ui_restore(lease)?;
        Ok(PreparedUiSelectionRestore {
            binding: &mut self.binding,
        })
    }
}
