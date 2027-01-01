use super::{FailureResultExt, TestResult, input};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::WorkspaceLifecycle;
use crate::root_runtime::StorybookRootError;
use katana_language_editor_egui::KucRootBindingReceipt;
use katana_ui_core::egui::text_command_surface::KucInteractionLocator;

#[path = "app_boundaries/evidence.rs"]
mod evidence;
#[path = "app_boundaries/fault.rs"]
mod fault;
#[path = "app_boundaries/fixture.rs"]
mod fixture;
#[path = "app_boundaries/gutter_positive.rs"]
mod gutter_positive;
#[path = "app_boundaries/io_terminal.rs"]
mod io_terminal;
#[path = "app_boundaries/requests.rs"]
mod requests;
#[path = "app_boundaries/root_identity.rs"]
mod root_identity;
#[path = "app_boundaries/save.rs"]
mod save;
#[path = "app_boundaries/save_assertions.rs"]
mod save_assertions;
#[path = "app_boundaries/save_fixture.rs"]
mod save_fixture;
#[path = "app_boundaries/shared_file_writer.rs"]
mod shared_file_writer;

use evidence::FrameEvidence;
use fixture::AppCase;

const INITIAL: &str = "abc\nsecond line\n";
const BOLD_DOCUMENT: &str = "**abc\nsecond line\n**";
const INSERTED: &str = "app-boundary-edit";
const FOREIGN: &str = "external writer\n";
