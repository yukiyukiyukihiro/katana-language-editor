use crate::functional_cases::FunctionalCase;
use katana_ui_core::egui::text_command_surface::FullTextCommandSurfaceMotionPlan;
use std::path::PathBuf;

const DEFAULT_SMOKE_FRAMES: usize = 120;
const MOTION_ARTIFACT_PATH: &str = "target/acceptance/kle-storybook-motion-artifact";
pub(crate) const WORKSPACE_PATH: &str = "target/kle-storybook-workspace";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorybookMode {
    Interactive,
    Smoke,
    InteractionCheck,
    ContractCheck,
    ContractPreflight,
    MotionArtifact,
    MotionPreflight,
    ConsumerArtifactPlan,
    ComponentDiagnosticCheck,
    ComponentDiagnosticMotion,
    ComponentDiagnosticSmoke,
}

pub struct StorybookArgs {
    pub mode: StorybookMode,
    pub frames: usize,
    frames_explicit: bool,
    pub artifact_output: PathBuf,
    pub consumer_plan_input: Option<PathBuf>,
    workspace_path: PathBuf,
    functional_case: Option<FunctionalCase>,
    workspace_explicit: bool,
}

impl StorybookArgs {
    pub fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut parsed = Self {
            mode: StorybookMode::Interactive,
            frames: DEFAULT_SMOKE_FRAMES,
            frames_explicit: false,
            artifact_output: PathBuf::from(MOTION_ARTIFACT_PATH),
            consumer_plan_input: None,
            workspace_path: PathBuf::from(WORKSPACE_PATH),
            functional_case: None,
            workspace_explicit: false,
        };
        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            if parsed.select_mode(&arg) {
                continue;
            }
            parsed.apply_option(&arg, &mut args)?;
        }
        parsed.validate_functional_case()?;
        Ok(parsed)
    }

    fn apply_option(
        &mut self,
        option: &str,
        args: &mut impl Iterator<Item = String>,
    ) -> Result<(), String> {
        match option {
            "--functional-case" => {
                self.functional_case = Some(FunctionalCase::parse(&next_value(
                    args,
                    "--functional-case",
                )?)?);
                Ok(())
            }
            "--frames" => self.set_frames(next_value(args, "--frames")?),
            "--artifact-output" => {
                self.artifact_output = PathBuf::from(next_value(args, option)?);
                Ok(())
            }
            "--consumer-plan-input" => {
                self.consumer_plan_input = Some(PathBuf::from(next_value(args, option)?));
                Ok(())
            }
            "--workspace-path" => self.set_workspace_path(next_value(args, "--workspace-path")?),
            value => Err(format!("unknown KLE Storybook argument: {value}")),
        }
    }

    fn set_frames(&mut self, value: String) -> Result<(), String> {
        self.frames = parse_frames(value)?;
        self.frames_explicit = true;
        Ok(())
    }

    fn set_workspace_path(&mut self, value: String) -> Result<(), String> {
        if value.is_empty() {
            return Err("--workspace-path must not be empty".into());
        }
        self.workspace_path = PathBuf::from(value);
        self.workspace_explicit = true;
        Ok(())
    }

    fn select_mode(&mut self, argument: &str) -> bool {
        let mode = match argument {
            "--interactive" => StorybookMode::Interactive,
            "--smoke" => StorybookMode::Smoke,
            "--interaction-check" => StorybookMode::InteractionCheck,
            "--contract-check" => StorybookMode::ContractCheck,
            "--contract-preflight" => StorybookMode::ContractPreflight,
            "--motion-artifact" => StorybookMode::MotionArtifact,
            "--motion-preflight" => StorybookMode::MotionPreflight,
            "--consumer-artifact-plan" => StorybookMode::ConsumerArtifactPlan,
            "--component-diagnostic-check" => StorybookMode::ComponentDiagnosticCheck,
            "--component-diagnostic-motion" => StorybookMode::ComponentDiagnosticMotion,
            "--component-diagnostic-smoke" => StorybookMode::ComponentDiagnosticSmoke,
            _ => return false,
        };
        self.mode = mode;
        true
    }

    pub fn resolved_artifact_output(&self) -> PathBuf {
        self.artifact_output.clone()
    }

    pub fn workspace_path(&self) -> &std::path::Path {
        &self.workspace_path
    }

    pub(crate) fn functional_case(&self) -> Option<FunctionalCase> {
        self.functional_case
    }

    pub(crate) fn workspace_is_explicit(&self) -> bool {
        self.workspace_explicit
    }

    fn validate_functional_case(&self) -> Result<(), String> {
        if self.functional_case.is_none() {
            return Ok(());
        }
        if !self.workspace_explicit {
            return Err("--functional-case requires an explicit --workspace-path".into());
        }
        if !matches!(
            self.mode,
            StorybookMode::InteractionCheck
                | StorybookMode::ContractCheck
                | StorybookMode::MotionArtifact
        ) {
            return Err("--functional-case requires a functional check or motion mode".into());
        }
        Ok(())
    }

    pub fn resolved_frames(&self) -> usize {
        if self.frames_explicit {
            return self.frames;
        }
        match self.mode {
            StorybookMode::MotionArtifact | StorybookMode::MotionPreflight
                if self.functional_case.is_none() =>
            {
                crate::functional_cases::PreparedMedia::stage_count()
            }
            StorybookMode::MotionArtifact | StorybookMode::ComponentDiagnosticMotion => {
                default_motion_artifact_frames()
            }
            _ => self.frames,
        }
    }

    pub fn interactive_frame_limit(&self) -> Option<usize> {
        self.frames_explicit.then_some(self.frames)
    }

    pub fn required_consumer_plan_input(&self) -> Result<&PathBuf, String> {
        self.consumer_plan_input
            .as_ref()
            .ok_or_else(|| "--consumer-artifact-plan requires --consumer-plan-input".to_string())
    }
}

fn default_motion_artifact_frames() -> usize {
    FullTextCommandSurfaceMotionPlan::minimum_frame_count() * 2
}

fn next_value(args: &mut impl Iterator<Item = String>, name: &str) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("missing value for KLE Storybook argument: {name}"))
}

fn parse_frames(value: String) -> Result<usize, String> {
    let frames = value
        .parse::<usize>()
        .map_err(|source| format!("invalid --frames value `{value}`: {source}"))?;
    if frames == 0 {
        return Err("--frames must be greater than 0".to_string());
    }
    Ok(frames)
}
