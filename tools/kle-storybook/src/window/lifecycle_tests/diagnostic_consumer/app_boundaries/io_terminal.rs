use super::{
    AppCase, FailureResultExt, FrameEvidence, INITIAL, StorybookRootError, TestResult, input,
};

#[path = "io_terminal/assertions.rs"]
mod assertions;
#[path = "io_terminal/fixture.rs"]
mod fixture;
#[path = "io_terminal/focus.rs"]
mod focus;

use assertions::{assert_delivery, assert_selection};
use fixture::IoCase;

#[test]
fn app_selection_readonly_file_delivery_terminal_keeps_original_io_after_drop_integration()
-> TestResult {
    let mut fixture = IoCase::new()?;
    let before = fixture.case.active_state()?;
    let sink = std::fs::read(fixture.case.sink())?;
    let (error, frame) = fixture.fail_selection()?;
    assert_selection(&fixture.case, &before)?;
    assert_eq!(std::fs::read(fixture.case.sink())?, sink);
    let original = assert_delivery(&error, frame)?;
    fixture.assert_terminal_and_drop(&error)?;
    assert_eq!(assert_delivery(&error, frame)?, original);
    Ok(())
}
