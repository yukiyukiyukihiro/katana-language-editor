#[path = "tests/capture.rs"]
mod capture;
#[path = "tests/cases_basic.rs"]
mod cases_basic;
#[path = "tests/cases_demo_pin.rs"]
mod cases_demo_pin;
#[path = "tests/cases_errors.rs"]
mod cases_errors;
#[path = "tests/cases_io.rs"]
mod cases_io;
#[path = "tests/cases_preservation.rs"]
mod cases_preservation;
#[path = "tests/cases_skips.rs"]
mod cases_skips;
#[path = "tests/expected.rs"]
mod expected;
#[path = "tests/filesystem.rs"]
mod filesystem;
#[path = "tests/fixture.rs"]
mod fixture;
#[path = "tests/host_state.rs"]
mod host_state;
#[path = "tests/literals.rs"]
mod literals;
#[path = "tests/model.rs"]
mod model;
#[path = "tests/runner.rs"]
mod runner;
#[path = "tests/stages.rs"]
mod stages;
#[path = "tests/state.rs"]
mod state;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
