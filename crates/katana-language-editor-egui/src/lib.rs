//! katana-language-editor-egui: egui implementation of LanguageEditor.
//!
//! egui host boundary for the KUC retained editor root.

mod before_input;
#[cfg(feature = "storybook-artifacts")]
pub use before_input::{
    ArtifactBeforeInputResult, EditorArtifactBeforeInputResult,
    HostProjectionArtifactBeforeInputResult,
};
pub use before_input::{
    BeforeInputError, BeforeInputResult, EditorBeforeInputResult, HostProjectionBeforeInputResult,
};

pub mod host_projection_provider;
pub mod kuc_root_binding;
pub mod root_editor;
pub use root_editor::input_stage::{
    BoundInputSession, BoundStageInput, ForwardedInput, InputStageKey, InputStageProvider,
    RestoredInputBefore, StageAttachments, StageAuthority, StageError, StageForwardError,
    StageOrigin, StageProjection, StageRestoreError, StageUnforwardedInput,
};

#[cfg(feature = "storybook-artifacts")]
pub use host_projection_provider::HostProjectionArtifactResult;
pub use host_projection_provider::{
    HostProjectionBinding, HostProjectionBindingError, HostProjectionClosedFrameResult,
    HostProjectionFrameResult, HostProjectionProvider, HostProjectionProviderError,
    HostUiSelectionRestoreError, PreparedUiSelectionRestore, RestoredUiSelection,
};
pub use kuc_root_binding::{
    ForwardedObservedKucFrame, KucRootBinding, KucRootBindingError, KucRootBindingReceipt,
    KucRootClosedFrameResult, UnforwardedKucFrame,
};
#[cfg(feature = "storybook-artifacts")]
pub use root_editor::EguiTextCommandSurfaceEditorArtifactResult;
pub use root_editor::{
    EguiTextCommandSurfaceEditor, EguiTextCommandSurfaceEditorClosedFrameResult,
    EguiTextCommandSurfaceEditorError, EguiTextCommandSurfaceEditorResult, PreparedEditorFrame,
};

#[cfg(test)]
mod kuc_root_binding_tests;
#[cfg(test)]
mod unforwarded_tests;
