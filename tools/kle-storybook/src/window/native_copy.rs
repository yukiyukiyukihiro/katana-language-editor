mod ax;
mod diagnostics;
mod evidence;
mod fixture;
mod frame;
mod grant;
mod grant_fs;
mod image;
mod input;
mod observation;
mod receipt;
mod rounds;
mod snapshot;

#[path = "../../tests/workspace_projection_candidate/native_clipboard.rs"]
mod native_clipboard;

#[path = "../../tests/workspace_projection_candidate/native_image_io.rs"]
mod native_image_io;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const ROUNDS: usize = 34;
const TEXT: &str = "abc";
const TAIL_LIMIT: usize = 32;
const CALLER_OPAQUE_TAG: u8 = 7;
const TEST_ID: &str = "window::native_copy::d07_app_copy_repeats_with_real_system_clipboard";

#[test]
fn d07_app_copy_repeats_with_real_system_clipboard() -> TestResult {
    let grant = grant::NativeGrant::qualify()?;
    let mut fixture = fixture::Fixture::new(&grant)?;
    let observed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fixture.focus()?;
        let mut frames = Vec::with_capacity(ROUNDS);
        for index in 0..ROUNDS {
            frames.push(fixture.copy_round(&grant, index)?);
        }
        fixture.finish(&grant, frames)
    }));
    let closed = fixture.directory.close().map_err(Into::into);
    let receipt = image::cleanup::settle(observed, vec![closed])?;
    grant.publish(&receipt)
}
