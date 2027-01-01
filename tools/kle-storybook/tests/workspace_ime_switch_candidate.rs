#[path = "workspace_ime_switch_candidate/capture.rs"]
mod capture;
#[path = "workspace_ime_switch_candidate/cases.rs"]
mod cases;
#[path = "workspace_projection_candidate/dispatch.rs"]
mod dispatch;
#[path = "workspace_projection_candidate/fixture.rs"]
mod fixture;
#[path = "workspace_ime_switch_candidate/input.rs"]
mod input;
#[path = "workspace_projection_candidate/root.rs"]
mod root;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
