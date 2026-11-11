use crate::root_runtime::StorybookRootError;
use crate::window::{StorybookWindow, WindowExitError, WindowLifecycleFailure};
use std::{error::Error, sync::Arc};

#[path = "window_poison_contract_tests.rs"]
mod poison;

type TestResult = Result<(), Box<dyn Error>>;
type WindowRun = fn(StorybookWindow, Option<usize>) -> Result<(), WindowExitError>;

pub(crate) struct WindowErrorContract;

impl WindowErrorContract {
    pub(crate) fn inspect(error: &WindowExitError, first: &StorybookRootError) -> TestResult {
        let lifecycle: Option<&WindowLifecycleFailure> = error.lifecycle();
        let native: Option<&eframe::Error> = error.native();
        let poisoned: bool = error.poisoned();
        let Some(WindowLifecycleFailure::Host(host)) = lifecycle else {
            return Err("typed lifecycle is unavailable outside window".into());
        };
        assert!(Arc::ptr_eq(&host.0, &first.0));
        assert!(matches!(native, Some(eframe::Error::AppCreation(_))));
        assert!(!poisoned);
        assert!(error.source().is_some());
        Ok(())
    }
}

#[test]
fn sibling_can_name_typed_window_run_return_without_native_execution() {
    let _: WindowRun = StorybookWindow::run;
}
