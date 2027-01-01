#[path = "support/fixture.rs"]
pub mod fixture;
#[path = "support/render.rs"]
pub mod render;
#[path = "support/root_navigation.rs"]
pub mod root_navigation;
#[path = "support/transport.rs"]
pub mod transport;

pub type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
