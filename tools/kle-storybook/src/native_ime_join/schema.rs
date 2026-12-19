use katana_ui_core::native_ime_evidence::{
    NativeFrameObservations, NativeObservationHashes, RgbaCropObservation,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TrustedIndex {
    pub(super) schema: String,
    pub(super) checkout_sha: String,
    pub(super) run_id: String,
    pub(super) attempt: String,
    pub(super) platforms: PlatformIndex,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PlatformIndex {
    pub(super) macos: ExpectedPlatform,
    pub(super) windows: ExpectedPlatform,
    pub(super) linux: ExpectedPlatform,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExpectedPlatform {
    pub(super) kuc_artifact_sha256: String,
    pub(super) kuc_expectations_sha256: String,
    pub(super) manifest_sha256: String,
    pub(super) os_transcript_sha256: String,
    pub(super) png_sha256: String,
    pub(super) window_observation_sha256: String,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct OsTranscript {
    pub(super) platform: String,
    pub(super) checkout_sha: String,
    pub(super) run_id: String,
    pub(super) attempt: String,
    pub(super) launch_challenge: String,
    pub(super) observed_app_pid: u32,
    pub(super) input_method: String,
    pub(super) input_origins: Vec<String>,
    pub(super) events: Vec<TranscriptEvent>,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct TranscriptEvent {
    pub(super) sequence: u64,
    pub(super) kind: String,
    pub(super) text: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WindowObservation {
    pub(super) schema: String,
    pub(super) platform: String,
    pub(super) process_id: u32,
    pub(super) launch_challenge: String,
    pub(super) frame: u64,
    pub(super) input: WindowInput,
    pub(super) root: WindowRoot,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WindowInput {
    pub(super) batches: Vec<WindowBatch>,
    pub(super) committed: String,
    pub(super) saw_preedit: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WindowBatch {
    pub(super) frame: u64,
    pub(super) events: Vec<WindowEvent>,
}
#[derive(Deserialize)]
#[serde(tag = "type", content = "text", rename_all = "snake_case")]
pub(super) enum WindowEvent {
    Preedit(String),
    Commit(String),
    AlternateTextPath,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct WindowRoot {
    pub(super) observation: WindowObservationFields,
    pub(super) media: WindowMedia,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct WindowObservationFields {
    pub(super) measurement: NativeFrameObservations,
    pub(super) crop: RgbaCropObservation,
    pub(super) hashes: NativeObservationHashes,
    pub(super) kuc_root_digest: String,
    pub(super) kuc_frame_serial: u64,
}
#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct WindowMedia {
    pub(super) image_path: String,
    pub(super) manifest_path: String,
    pub(super) image_sha256: String,
    pub(super) pixel_sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ArtifactManifest {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) png_sha256: String,
    pub(super) pixel_hash: String,
    pub(super) root_record_hash: String,
    pub(super) png_path: String,
}
