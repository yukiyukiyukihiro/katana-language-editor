use super::history_frame_observation as capture;
use super::*;
use katana_language_editor::editing::{ByteSelection, DocumentSnapshot, EditTransaction};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucUiSelectionSnapshot,
};
use kle_storybook_host::{
    DirectDocumentHistory, HistoryBinding, HistoryTransitionError, ObservedDocumentHistory,
};

#[path = "observed_history/command_body.rs"]
mod command_body;
#[path = "observed_history/failures.rs"]
mod failures;
#[path = "observed_history/fixture.rs"]
mod fixture;
#[path = "observed_history/live_validation.rs"]
mod live_validation;
#[path = "observed_history/migration.rs"]
mod migration;
#[path = "observed_history/noop.rs"]
mod noop;
#[path = "observed_history/redo_regression.rs"]
mod redo_regression;
#[path = "observed_history/refocus.rs"]
mod refocus;
#[path = "observed_history/time.rs"]
mod time;

const START: f64 = 100.0;
const RAPID: f64 = 100.1;
const LATER: f64 = 101.2;

fn binding() -> TestResult<HistoryBinding> {
    Ok(HistoryBinding {
        document: "123fce57-4425-49e7-94e1-b3ffaf58c191".parse()?,
        root: "b7bc5985-c70a-42a2-a424-8d1121032ba7".parse()?,
    })
}
