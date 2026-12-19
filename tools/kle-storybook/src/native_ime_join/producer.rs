use super::invocation::{ExpectedIdentity, NativeImeJoin};
use super::io::invalid;
use super::platform_files::PlatformFiles;
use super::schema::ExpectedPlatform;
use super::verifier::verify_platform;
use serde::Serialize;
use std::{error::Error, ffi::OsString, path::Path};

const ARGUMENT_COUNT: usize = 5;
const MARKER: &str = "KLE_NATIVE_IME_PROVENANCE_V1=";

#[derive(Serialize)]
struct PlatformMarker<'a> {
    attempt: &'a str,
    checkout_sha: &'a str,
    files: ExpectedPlatform,
    platform: &'a str,
    run_id: &'a str,
    schema: &'static str,
}

impl NativeImeJoin {
    pub(crate) fn verify_platform(
        args: impl IntoIterator<Item = OsString>,
    ) -> Result<String, Box<dyn Error>> {
        let fields: Vec<_> = args.into_iter().take(ARGUMENT_COUNT + 1).collect();
        let [directory, platform, checkout, run_id, attempt]: [OsString; ARGUMENT_COUNT] =
            fields.try_into().map_err(|_| {
                invalid("expected exactly DIRECTORY PLATFORM CHECKOUT_SHA RUN_ID ATTEMPT")
            })?;
        let platform = platform
            .to_str()
            .ok_or_else(|| invalid("platform must be UTF-8"))?;
        if platform != std::env::consts::OS || !super::PLATFORMS.contains(&platform) {
            return Err(invalid("native IME producer platform does not match this OS").into());
        }
        let expected = ExpectedIdentity::parse(checkout, run_id, attempt)?;
        let files = PlatformFiles::read(Path::new(&directory), None)?;
        verify_platform(&files, platform, &expected)?;
        /* WHY: 検証後にファイルを読み直して、異なる原本のハッシュを発行しない。 */
        let marker = PlatformMarker {
            attempt: &expected.attempt,
            checkout_sha: &expected.checkout_sha,
            files: files.into_digests(),
            platform,
            run_id: &expected.run_id,
            schema: "kle-native-ime-platform-provenance-v1",
        };
        Ok(format!("{MARKER}{}", serde_json::to_string(&marker)?))
    }
}
