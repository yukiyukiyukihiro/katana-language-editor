use crate::root_runtime::FinishedRoot;
use eframe::egui;
use serde::Serialize;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

mod input;
mod record;
#[cfg(test)]
mod tests;

use input::{InputTranscript, ObservedBatch};

const OUTPUT_ENV: &str = "KLE_STORYBOOK_NATIVE_IME_CAPTURE_DIR";
const CHALLENGE_ENV: &str = "KLE_STORYBOOK_NATIVE_IME_CHALLENGE";
const CHALLENGE_HEX_LENGTH: usize = 64;
const SEED: &str = "\u{2606}";
pub(crate) const EXPECTED_COMMIT: &str = "\u{65e5}\u{672c}\u{8a9e}\u{2b50}\u{fe0f}";

pub(super) struct NativeEvidenceCapture {
    output: PathBuf,
    challenge: String,
    raw: Option<ObservedBatch>,
    claimed: Option<(u64, ObservedBatch)>,
    transcript: InputTranscript,
    finished: bool,
}

#[derive(Serialize)]
struct WindowObservation<'a> {
    schema: &'static str,
    platform: &'static str,
    process_id: u32,
    launch_challenge: &'a str,
    frame: u64,
    input: &'a InputTranscript,
    root: record::FrameEvidence,
}

impl NativeEvidenceCapture {
    pub(super) fn from_environment(
        workspace: &Path,
        frame_limit: Option<usize>,
    ) -> io::Result<Option<Self>> {
        let Some(output) = std::env::var_os(OUTPUT_ENV) else {
            return Ok(None);
        };
        let challenge = std::env::var(CHALLENGE_ENV)
            .map_err(|_| invalid("native observation requires a driver launch challenge"))?;
        Self::new(workspace, PathBuf::from(output), challenge, frame_limit).map(Some)
    }

    fn new(
        workspace: &Path,
        output: PathBuf,
        challenge: String,
        frame_limit: Option<usize>,
    ) -> io::Result<Self> {
        if frame_limit.is_some() || !workspace.is_absolute() || !output.is_absolute() {
            return Err(invalid(
                "native observation requires absolute paths and no frame limit",
            ));
        }
        validate_challenge(&challenge)?;
        verify_workspace(workspace)?;
        std::fs::create_dir(&output)?;
        Ok(Self {
            output,
            challenge,
            raw: None,
            claimed: None,
            transcript: InputTranscript::default(),
            finished: false,
        })
    }

    pub(super) fn observe_raw_input(&mut self, input: &egui::RawInput) {
        /* WHY: 非表示中の再配信を二重計上しないよう、実描画までは最新バッチだけを保持する。 */
        self.raw = ObservedBatch::from_raw(input);
    }

    pub(super) fn claim_frame(&mut self, frame: u64) -> bool {
        self.claimed = self.raw.take().map(|batch| (frame, batch));
        self.claimed.is_some() && !self.finished
    }

    pub(super) fn finish_frame(&mut self, frame: u64, root: &FinishedRoot) -> io::Result<bool> {
        let Some((claimed, batch)) = self.claimed.take() else {
            return Ok(false);
        };
        if claimed != frame {
            return Err(invalid(
                "native input batch did not belong to the forwarded frame",
            ));
        }
        if self.finished || !self.transcript.record(frame, batch)? {
            return Ok(false);
        }
        self.write_observation(frame, root)?;
        self.finished = true;
        Ok(true)
    }

    fn write_observation(&self, frame: u64, root: &FinishedRoot) -> io::Result<()> {
        let root = record::capture(root, &self.output, EXPECTED_COMMIT)
            .map_err(|error| invalid(format!("KUC native root observation rejected: {error}")))?;
        let observation = WindowObservation {
            schema: "kle-native-window-observation-v1",
            platform: std::env::consts::OS,
            process_id: std::process::id(),
            launch_challenge: &self.challenge,
            frame,
            input: &self.transcript,
            root,
        };
        let mut file = std::fs::File::create_new(self.output.join("window-observation.json"))?;
        serde_json::to_writer_pretty(&mut file, &observation)?;
        file.sync_all()
    }

    pub(super) fn require_finished(&self) -> io::Result<()> {
        if self.finished {
            Ok(())
        } else {
            Err(invalid(
                "native window closed without the required IME observation",
            ))
        }
    }
}

fn verify_workspace(workspace: &Path) -> io::Result<()> {
    let mut entries = workspace.read_dir()?;
    let entry = entries.next().transpose()?;
    if let Some(entry) = entry
        && entry.file_name() == "document.md"
        && entry.file_type()?.is_file()
        && entries.next().transpose()?.is_none()
        && std::fs::read(entry.path())? == SEED.as_bytes()
    {
        return Ok(());
    }
    Err(invalid(
        "native observation requires an isolated workspace with only the exact seed",
    ))
}

fn validate_challenge(challenge: &str) -> io::Result<()> {
    if challenge.len() == CHALLENGE_HEX_LENGTH
        && challenge
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        Ok(())
    } else {
        Err(invalid(
            "native observation requires a 64-digit lowercase hex launch challenge",
        ))
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message.into())
}
