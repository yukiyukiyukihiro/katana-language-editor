use serde::Serialize;

#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(super) enum CaseId {
    Insert,
    UndoConflict,
    PublishFailure,
}

#[derive(Serialize)]
pub(in crate::window::native_copy) struct Images {
    pub(super) schema: &'static str,
    pub(super) source_bytes: Vec<u8>,
    pub(super) cases: Vec<Case>,
}

#[derive(Serialize)]
pub(super) struct Case {
    pub(super) case_id: CaseId,
    pub(super) source_path: &'static str,
    pub(super) clipboard_verified: bool,
    pub(super) focus_frame: super::frame::Frame,
    pub(super) preparation: super::frame::Frame,
    pub(super) frame: super::frame::Frame,
    pub(super) before: super::document::Document,
    pub(super) after: super::document::Document,
    pub(super) effect: super::delivery::Effect,
    pub(super) files: super::files::Files,
    pub(super) settings: super::settings::Settings,
    pub(super) cleanup: Cleanup,
    pub(super) failure_condition: Option<FailureCondition>,
}

#[derive(Default, Serialize)]
pub(super) struct Cleanup {
    pub(super) immutable_during: Option<u32>,
    pub(super) immutable_restored: Option<u32>,
    pub(super) fixture_closed: bool,
}

#[derive(Serialize)]
pub(super) struct FailureCondition {
    pub(super) asset_mode: u32,
    pub(super) parent_mode: u32,
    pub(super) parent_probe_before: bool,
    pub(super) parent_probe_after: bool,
}
