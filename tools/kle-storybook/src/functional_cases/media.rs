use super::{ExpectedDocument as Doc, InputFailure, ORIGINAL, SECONDARY, StorybookHost};
use crate::args::{StorybookArgs, WORKSPACE_PATH};
use crate::functional_run::FunctionalRunState;
use katana_ui_core::egui::VariableViewportMotionArtifact;
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

mod frames;
mod index;
mod output;
#[cfg(test)]
mod tests;
use frames::capture_stage;
use index::{CapturedStage, write_stage_index};
use output::MediaOutput;
type MediaResult<T = ()> = Result<T, Box<dyn Error>>;
const RESIZE_WIDTH: f32 = 1024.0;
const RESIZE_HEIGHT: f32 = 640.0;
const FRAMES_PER_STAGE: usize = 2;

#[derive(Clone, Copy, Debug)]
enum Stage {
    Original,
    Selected,
    Preedit,
    Commit,
    Resize,
}
const STAGES: &[Stage] = &[
    Stage::Original,
    Stage::Selected,
    Stage::Preedit,
    Stage::Commit,
    Stage::Resize,
];

pub(crate) struct PreparedMedia {
    root: PathBuf,
    output: MediaOutput,
}

impl PreparedMedia {
    pub(crate) fn stage_count() -> usize {
        STAGES.len() * FRAMES_PER_STAGE
    }

    pub(crate) fn prepare(args: &StorybookArgs) -> MediaResult<Self> {
        if !args.workspace_is_explicit() {
            return Err(
                InputFailure::Observation("motion requires explicit --workspace-path").into(),
            );
        }
        Self::prepare_workspace(args, args.workspace_path())
    }

    pub(crate) fn prepare_workspace(args: &StorybookArgs, workspace: &Path) -> MediaResult<Self> {
        let root = validate_fixture(workspace)?;
        reject_default_workspace(&root)?;
        if args.resolved_frames() != Self::stage_count() {
            return Err(InputFailure::Observation(
                "motion frame count must match named media stages",
            )
            .into());
        }
        let output = MediaOutput::new(&args.resolved_artifact_output(), &root)?;
        Ok(Self { root, output })
    }
}

fn reject_default_workspace(root: &Path) -> MediaResult {
    match fs::canonicalize(WORKSPACE_PATH) {
        Ok(default) if default == root => {
            Err(InputFailure::Observation("default workspace is not a media fixture").into())
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn validate_fixture(path: &Path) -> MediaResult<PathBuf> {
    if !fs::symlink_metadata(path)?.file_type().is_dir() {
        return Err(InputFailure::Observation("media workspace must be a real directory").into());
    }
    let root = fs::canonicalize(path)?;
    let entries = fs::read_dir(&root)?.collect::<Result<Vec<_>, _>>()?;
    if entries.len() != 2 {
        return Err(
            InputFailure::Observation("media fixture must contain exactly two documents").into(),
        );
    }
    for (name, expected) in [("document.md", ORIGINAL), ("second.md", SECONDARY)] {
        let document = root.join(name);
        if !fs::symlink_metadata(&document)?.file_type().is_file()
            || fs::read(&document)? != expected.as_bytes()
        {
            return Err(InputFailure::Observation("media fixture document mismatch").into());
        }
    }
    Ok(root)
}

impl PreparedMedia {
    pub(crate) fn write(
        mut self,
        host: &mut StorybookHost,
    ) -> MediaResult<VariableViewportMotionArtifact> {
        host.prepare_input_case(&self.root)?;
        let stages = self.capture_all(host)?;
        let output_directory = self.output.directory().to_owned();
        let artifact = self.output.finish()?;
        write_stage_index(&output_directory, &stages)?;
        Ok(artifact)
    }

    fn capture_all(&mut self, host: &mut StorybookHost) -> MediaResult<Vec<CapturedStage>> {
        let mut captured = Vec::with_capacity(STAGES.len());
        let mut previous_dimensions = None;
        for &stage in STAGES {
            let result = capture_stage(
                host,
                &mut self.output,
                &self.root,
                stage,
                previous_dimensions,
            )?;
            previous_dimensions = Some(result.dimensions);
            captured.push(result);
        }
        Ok(captured)
    }
}

impl Stage {
    fn semantic_name(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Selected => "selected",
            Self::Preedit => "preedit",
            Self::Commit => "commit",
            Self::Resize => "resize",
        }
    }

    fn label(self, settled: bool) -> &'static str {
        match (self, settled) {
            (Self::Original, false) => "media original input",
            (Self::Original, true) => "media original settled",
            (Self::Selected, false) => "media selected input",
            (Self::Selected, true) => "media selected settled",
            (Self::Preedit, false) => "media preedit input",
            (Self::Preedit, true) => "media preedit settled",
            (Self::Commit, false) => "media commit input",
            (Self::Commit, true) => "media commit settled",
            (Self::Resize, false) => "media resize input",
            (Self::Resize, true) => "media resize settled",
        }
    }

    fn expected(self) -> Doc {
        match self {
            Self::Original => Doc::INITIAL,
            Self::Selected | Self::Preedit => Doc::SELECTED,
            Self::Commit | Self::Resize => Doc::TYPED,
        }
    }

    fn input(self) -> egui::RawInput {
        let mut input = FunctionalRunState::input();
        input.events = match self {
            Self::Selected => FunctionalRunState::select_all(),
            Self::Preedit => vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "かな".into(),
                active_range_chars: None,
            })],
            Self::Commit => vec![egui::Event::Ime(egui::ImeEvent::Commit("入力".into()))],
            _ => Vec::new(),
        };
        if matches!(self, Self::Resize) {
            input.screen_rect = Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(RESIZE_WIDTH, RESIZE_HEIGHT),
            ));
        }
        input
    }

    fn settled_input(self) -> egui::RawInput {
        let mut input = self.input();
        input.events.clear();
        input
    }
}
