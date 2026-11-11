use super::super::TestResult;
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactory, KucGlobalAction,
    KucGlobalActionTarget, KucGlobalActionsProjection, KucGlobalShortcut,
};
use kle_storybook_host::WorkspaceLeaseProvider;

pub(super) fn target() -> KucGlobalActionTarget {
    KucGlobalActionTarget::from_opaque_bytes(b"b1-save")
}

pub(super) fn context(
    root: &std::path::Path,
) -> TestResult<kle_storybook_host::WorkspaceOwnerContext> {
    super::context(root)
}

pub(super) fn make_root(
    provider: &mut WorkspaceLeaseProvider,
) -> TestResult<EguiTextCommandSurfaceHostRoot> {
    let lease = provider.retain_lease().map_err(|e| format!("{e:?}"))?;
    let action = KucGlobalAction::new(
        target(),
        "Save",
        KucGlobalShortcut::new(egui::Key::F, egui::Modifiers::ALT),
    );
    EguiTextCommandSurfaceRootFactory::new()
        .retain_with_lease(
            lease.with_global_actions(KucGlobalActionsProjection::new("Actions").action(action)),
        )
        .map_err(|e| format!("{e:?}").into())
}
