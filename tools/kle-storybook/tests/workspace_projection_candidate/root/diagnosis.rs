use super::TestResult;
use egui::{
    FullOutput, RawInput,
    accesskit::{NodeId, Role, TreeUpdate},
};
use katana_ui_core::text_surface::TextSurfaceEvent;
use serde_json::{Value, json};
use std::{error::Error, fmt, fs::File, io::Write, path::PathBuf};

pub(super) enum Diagnosis {
    Off,
    On {
        file: File,
        frame: usize,
        previous_focus: Option<NodeId>,
    },
}

impl Diagnosis {
    pub(super) fn new() -> TestResult<Self> {
        let Some(directory) = std::env::var_os("KLE_IME_FOCUS_DIAG_DIR") else {
            eprintln!("KLE IME focus diagnosis Off: KLE_IME_FOCUS_DIAG_DIR unset");
            return Ok(Self::Off);
        };
        let directory = PathBuf::from(directory);
        if !directory.is_dir() {
            return Err(format!(
                "KLE_IME_FOCUS_DIAG_DIR is not a directory: {}",
                directory.display()
            )
            .into());
        }
        let (file, path) = tempfile::Builder::new()
            .prefix("focus-")
            .suffix(".jsonl")
            .tempfile_in(directory)?
            .keep()?;
        eprintln!("KLE IME focus diagnosis On: {}", path.display());
        Ok(Self::On {
            file,
            frame: 0,
            previous_focus: None,
        })
    }

    pub(super) fn input(&mut self, raw: &RawInput) -> TestResult {
        let Self::On { frame, .. } = self else {
            return Ok(());
        };
        *frame += 1;
        self.write(
            "input",
            json!({
                "test": std::thread::current().name(),
                "window_focused": raw.focused,
                "events": raw.events.iter().map(|event| format!("{event:?}")).collect::<Vec<_>>(),
            }),
        )
    }

    pub(super) fn output(&mut self, output: &FullOutput, passes: usize) -> TestResult {
        let Self::On { previous_focus, .. } = self else {
            return Ok(());
        };
        let data = ax_output(output, passes, *previous_focus);
        *previous_focus = output
            .platform_output
            .accesskit_update
            .as_ref()
            .map(|ax| ax.focus);
        self.write("final-output", data)
    }

    pub(super) fn delivery(
        &mut self,
        text: &[TextSurfaceEvent],
        effects_before: usize,
        effects_after: usize,
        forwarded: &TestResult,
    ) -> TestResult {
        if matches!(self, Self::Off) {
            return Ok(());
        }
        let text = text
            .iter()
            .map(|event| format!("{event:?}"))
            .collect::<Vec<_>>();
        self.write(
            "delivery",
            json!({
                "text_events": text,
                "effects_before": effects_before, "effects_after": effects_after,
                "forward_ok": forwarded.is_ok(),
                "forward_error": forwarded.as_ref().err().map(ToString::to_string),
            }),
        )
    }

    fn write(&mut self, phase: &str, data: Value) -> TestResult {
        let Self::On { file, frame, .. } = self else {
            return Ok(());
        };
        serde_json::to_writer(
            &mut *file,
            &json!({
                "phase": phase, "frame": *frame, "data": data,
            }),
        )?;
        file.write_all(b"\n")?;
        file.flush()?;
        Ok(())
    }

    pub(super) fn rendered<T, E: Error + 'static>(
        frames: Vec<Result<T, E>>,
        completed: usize,
        recorded: TestResult,
    ) -> TestResult<T> {
        let primary = super::frame_results::finish(frames, completed)
            .map_err(|error| -> Box<dyn Error> { Box::new(error) });
        Self::finish(primary, recorded)
    }

    pub(super) fn finish<T>(primary: TestResult<T>, recorded: TestResult) -> TestResult<T> {
        match (primary, recorded) {
            (Err(primary), Err(diagnostic)) => Err(Box::new(CombinedFailure {
                primary,
                diagnostic,
            })),
            (Err(primary), Ok(())) => Err(primary),
            (Ok(_), Err(diagnostic)) => Err(diagnostic),
            (Ok(value), Ok(())) => Ok(value),
        }
    }
}

fn ax_output(output: &FullOutput, passes: usize, previous: Option<NodeId>) -> Value {
    let ax = output.platform_output.accesskit_update.as_ref();
    let focus = ax.map(|update| update.focus);
    let focused = ax.and_then(|update| update.nodes.iter().find(|(id, _)| *id == update.focus));
    json!({
        "rendered_passes": passes,
        "completed_passes": output.platform_output.num_completed_passes,
        "accesskit_update_present": ax.is_some(),
        "focused_node_present": focused.is_some(),
        "focused_role": focused.map(|(_, node)| format!("{:?}", node.role())),
        "focused_multiline": focused.map(|(_, node)| node.role() == Role::MultilineTextInput),
        "focus_changed_from_previous": previous.zip(focus).map(|(old, new)| old != new),
        "nodes": ax.map(ax_nodes),
    })
}

fn ax_nodes(update: &TreeUpdate) -> Vec<Value> {
    update
        .nodes
        .iter()
        .map(|(id, node)| {
            json!({
                "focused": *id == update.focus,
                "role": format!("{:?}", node.role()),
                "focus_action": node.supports_action(egui::accesskit::Action::Focus),
                "disabled": node.is_disabled(), "hidden": node.is_hidden(),
            })
        })
        .collect()
}

#[derive(Debug)]
struct CombinedFailure {
    primary: Box<dyn Error>,
    diagnostic: Box<dyn Error>,
}

impl fmt::Display for CombinedFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}; focus diagnosis I/O also failed: {}",
            self.primary, self.diagnostic,
        )
    }
}

impl Error for CombinedFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.primary.as_ref())
    }
}
