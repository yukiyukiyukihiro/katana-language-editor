use super::*;

type Editor = EguiTextCommandSurfaceEditor<LeaseProvider>;

#[path = "artifact_before_input/driver.rs"]
mod driver;
#[path = "artifact_before_input/failures.rs"]
mod failures;
#[path = "artifact_before_input/fixtures.rs"]
mod fixtures;
#[path = "artifact_before_input/success.rs"]
mod success;
