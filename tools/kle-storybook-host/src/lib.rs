mod clipboard;
mod clipboard_effects;
mod commands;
mod context;
mod effects;
mod event_batch;
mod global_operation;
pub use global_operation::WorkspaceGlobalOperation;
mod filename_dialog;
mod filename_search;
mod floating;
mod format_document;
mod format_document_types;
mod format_preparation;
mod format_settings;
mod history_effects;
mod history_input;
mod history_selection;
mod host;
mod host_error;
mod host_history;
mod icons;
mod image_asset_io;
mod image_asset_path;
mod image_clipboard;
mod image_ingest;
mod projection;
mod provider;
mod search;
mod search_decorations;
mod search_dialog_event;
mod search_dialog_option;
mod search_events;
mod search_navigation;
mod status;
mod storage;
mod storage_host;
mod tab_drag_admission;
mod tab_drag_resolution;
mod text_document_registry;
mod text_lifecycle;
mod toolbar;
mod workspace_content;
mod workspace_diagnostics;
mod workspace_group_store;
mod workspace_markdown_dialog;
mod workspace_markdown_search;
mod workspace_navigation_coordinator;
mod workspace_owner;
mod workspace_search;

#[cfg(any(test, feature = "internal-test-fixtures"))]
pub mod test_support;

pub use workspace_owner::projection::{
    BoundObservedRuntime, ObservedDocumentEffectError, PendingDocumentEffect, StagedDocumentFrame,
    StagedForwardError, WorkspaceDiagnosticNavigation, WorkspaceDiagnosticNavigationError,
    WorkspaceDiagnosticRow, WorkspaceInputScope,
};

pub use workspace_owner::WorkspaceScanSetupError;
pub use workspace_owner::{
    WorkspaceDialogError, WorkspaceDialogLabels, WorkspaceDialogLog, WorkspaceDialogOutcome,
    WorkspaceSearchDialog,
};
pub use workspace_search::{WorkspaceScanOptions, WorkspaceSearchScanner};

pub use workspace_group_store::bootstrap::{
    BootstrapClipboard, BootstrapEffect, BootstrapEvent, BootstrapLoad, BootstrapParse,
    BootstrapSource, WorkspaceBootstrap, WorkspaceBootstrapError, WorkspaceBootstrapInput,
    WorkspaceBootstrapReport,
};

pub use clipboard::ClipboardError;
pub use filename_dialog::{
    FilenameDialogInputError, FilenameDialogLabels, FilenameDialogProjection,
    FilenameDialogProjectionError, FilenameDialogSelection, FilenameDialogSession,
};
pub use filename_search::{
    FilenameEntry, FilenameFilterSnapshot, FilenameSearchInput, FilenameSearchOutcome,
    FilenameSearchState, FilenameWorkspace,
};
pub use format_document::{FormatDocument, FormatDocumentError, FormatDocumentSaveError};
pub use format_document_types::{FormatDocumentResult, FormatSaveOutcome};
pub use format_preparation::{FormatPreparation, FormatPreparationError, FormatPreparationKind};
pub use format_settings::{
    FormatConfigOrigin, FormatSettings, RejectedFormatConfig, ResolvedFormatSettings,
};
pub(crate) use history_input::HistoryObservation;
pub use history_input::standalone::{
    ForwardedStandaloneInput, StandaloneForwardError, StandaloneHistoryError, StandaloneInputScope,
};
pub use history_input::{HistoryInputDocument, PreparedHistoryPreview};
#[path = "workspace_owner/projection/staging/observed_frame.rs"]
mod observed_frame;
pub use history_selection::HistorySelectionPoint;
pub use host::{
    DocumentState, FunctionalEditorHost, HistoryRestoreExecutionError, HostError, INITIAL_DOCUMENT,
};
pub use host_history::{
    DirectDocumentHistory, HistoryBinding, HistoryMovePlan, HistoryTransitionError,
    MigrationFailure, ObservedDocumentHistory,
};
pub use image_asset_io::ImageAssetError;
pub use image_asset_path::{ImageAssetPlan, ImageAssetSettings};
pub use katana_language_editor::search::workspace_content::WorkspaceContentOptions;
pub use katana_language_editor_egui::EguiTextCommandSurfaceEditor;
pub use observed_frame::{
    CompleteRuntimeError, ObservedFrameError, ObservedIsolatedHistoryError, ObservedShowError,
    ObservedShowObserverError, ObservedStagedDocumentFrame,
};
pub use provider::LeaseProvider;
pub use search::SearchState;
pub use storage::StorageError;
pub use tab_drag_admission::{TabDragAdmission, TabDragAdmissionError, TabDragTerminal};
pub use tab_drag_resolution::{TabDragReorder, TabDragResolveError};
pub use text_document_registry::{
    Activation, PreparedTextGroupCreation, TextDocumentRegistry, TextReorderError,
    TextReorderOutcome, TextRestoreError, TextTabGroup, TextTabGroups,
};
pub use workspace_content::{
    WorkspaceContentHit, WorkspaceContentSearch, WorkspaceContentSearchReport,
    WorkspaceContentUnreadable,
};
pub use workspace_diagnostics::{
    TabReorderReceipt, WorkspaceReportLog, WorkspaceReportReceipt, WorkspaceReportSeverity,
};
pub use workspace_group_store::{
    AppGroupStore, CallerOwnedDocuments, DocumentAdmissionError, SaveAttempt, SaveFailure,
    SaveOutcome, SaveSkip, SaveStage, WorkspaceSaveInput, WorkspaceSaveReport,
};
pub use workspace_markdown_dialog::{WorkspaceMarkdownDialogError, WorkspaceMarkdownDialogSession};
pub use workspace_markdown_dialog::{
    WorkspaceMarkdownHistoryActions, WorkspaceMarkdownHistoryError,
    WorkspaceMarkdownHistoryOutcome, WorkspaceMarkdownHistoryProjection,
};
pub use workspace_markdown_search::{
    WorkspaceMarkdownSearchInput, WorkspaceMarkdownSearchOutcome, WorkspaceMarkdownSearchState,
    WorkspaceMarkdownSearchTrigger,
};
pub use workspace_navigation_coordinator::{
    DirectDocumentRestoreReport, GroupDocumentAddReport, GroupDocumentCreateReport,
    GroupDocumentOpenContext, InlineRenameDelivery, PendingDocumentOpenReport,
};
pub use workspace_navigation_coordinator::{
    DocumentOpenContext, DocumentReorderDiagnostic, DocumentReorderReport, DocumentSelectionError,
    DocumentSelectionOutcome, DocumentSelectionReport, GroupLifecycleAction, GroupLifecycleSave,
    SelectionIntent, TextAccessPolicy, UnavailableDocumentEffect, WorkspaceNavigationCoordinator,
    WorkspaceOpenError, WorkspaceUnsupportedKind, WorkspaceViewMode,
};
pub use workspace_search::{WorkspaceSearchEntry, WorkspaceSearchSnapshot};

pub use workspace_owner::{
    WorkspaceEffectLog, WorkspaceEffectOutcome, WorkspaceLeaseProvider, WorkspaceProjectionError,
    WorkspaceRejection, WorkspaceTabDragCheckpoint,
};

pub use workspace_owner::{
    ActiveDocumentView, GroupPopupActionSelection, GroupPopupActionSelectionError,
    GroupPopupApplyError, GroupPopupApplyResult, WorkspaceAppOwner, WorkspaceBindingStamp,
    WorkspaceBulkClose, WorkspaceCloseOutcome, WorkspaceCloseReport, WorkspaceCloseRequest,
    WorkspaceCloseRequestError, WorkspaceDiagnosticError, WorkspaceDiagnosticReport,
    WorkspaceDiagnosticSource, WorkspaceDocumentView, WorkspaceFilenameSelectionError,
    WorkspaceFilenameSelectionResult, WorkspaceOperation, WorkspaceOwnerContext,
    WorkspaceOwnerFault, WorkspaceOwnerUnavailable, WorkspaceOwnerView, WorkspacePinReport,
    WorkspaceSearchView, WorkspaceTabEntry, WorkspaceTabLog, WorkspaceTabOutcome,
    WorkspaceTabRejection,
};

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "image_asset_path_tests.rs"]
mod image_asset_path_tests;
