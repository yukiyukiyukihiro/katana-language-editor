mod cases;
pub(super) mod cleanup;
mod delivery;
mod document;
mod files;
mod frame;
mod immutable;
mod schema;
mod settings;

use super::{TestResult, fixture::Fixture, grant::NativeGrant, native_clipboard, native_image_io};
pub(super) use schema::Images;
use schema::{Case, CaseId};

const SOURCE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../kle-storybook-host/src/image_clipboard/fixtures/colors.jpg"
));
const ASSET: &str = "images/fixed.jpg";
const MARKDOWN: &str = "![](images/fixed.jpg)";
const SOURCE_LEN: usize = 868;

pub(super) fn produce(grant: &NativeGrant) -> TestResult<Images> {
    assert_eq!(SOURCE.len(), SOURCE_LEN);
    let mut cases = Vec::new();
    for id in [CaseId::Insert, CaseId::UndoConflict, CaseId::PublishFailure] {
        cases.push(produce_case(grant, id)?);
    }
    Ok(Images {
        schema: "kle.d3.app-native-image.frames.v1",
        source_bytes: SOURCE.to_vec(),
        cases,
    })
}

fn produce_case(grant: &NativeGrant, id: CaseId) -> TestResult<Case> {
    let mut fixture = Fixture::with_ingest(grant, Some(settings::ingest_value()?))?;
    let mut cleanup = schema::Cleanup::default();
    let observed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        cases::observe(&mut fixture, grant, id, &mut cleanup)
    }));
    let restored = immutable::restore(&fixture, id, &mut cleanup);
    let closed = fixture.directory.close().map_err(Into::into);
    cleanup.fixture_closed = closed.is_ok();
    let mut case = cleanup::settle(observed, vec![restored, closed])?;
    case.cleanup = cleanup;
    Ok(case)
}

fn seed(fixture: &Fixture, grant: &NativeGrant) -> TestResult<bool> {
    grant.verify()?;
    let source = fixture.directory.path().join("input.jpg");
    std::fs::write(&source, SOURCE)?;
    let url = native_image_io::image_path_payload(&source)?;
    let seeded = native_clipboard::seed(&url)?;
    grant.verify()?;
    let matched = native_clipboard::matches(&url)?;
    if !seeded || !matched {
        return Err("image clipboard seed/readback mismatch; bytes redacted".into());
    }
    Ok(true)
}
