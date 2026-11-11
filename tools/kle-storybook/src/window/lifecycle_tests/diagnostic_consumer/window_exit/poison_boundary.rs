use super::{FailureResultExt, TestResult, first_failure};
use crate::root_runtime::StorybookRootError;
use crate::window::exit::{WindowExitError, WindowLifecycleFailure};
use std::{error::Error, sync::Mutex};

#[cfg(all(test, not(panic = "unwind")))]
compile_error!("D11 real mutex poison tests require panic=unwind; abort is not a skip");

#[path = "poison_boundary/aggregate.rs"]
mod aggregate;
#[path = "poison_boundary/raw_constructor.rs"]
mod raw_constructor;
#[path = "poison_boundary/stimulus.rs"]
mod stimulus;

type Slot = Mutex<Option<WindowLifecycleFailure>>;
use aggregate::PoisonedExit;

#[test]
fn actual_poison_keeps_first_host_and_native_error_unit() -> TestResult {
    let directory = tempfile::tempdir()?;
    let first = first_failure(directory.path())?;
    let observed = PoisonedExit::collect(first)?;
    drop(directory);
    let retained = observed.expected_host()?;
    crate::tests::WindowErrorContract::inspect_poisoned_host(
        &observed.error,
        &retained,
        observed.native_source,
    )
}

#[test]
fn actual_poison_keeps_raw_workspace_failure_after_drop_unit() -> TestResult {
    let directory = tempfile::tempdir()?;
    let first = raw_constructor::RawConstructor::failure(directory.path())?;
    let observed = PoisonedExit::collect(first)?;
    drop(directory);
    let retained = observed.expected_host()?;
    crate::tests::WindowErrorContract::inspect_poisoned_raw_host(
        &observed.error,
        &retained,
        observed.native_source,
    )
}
