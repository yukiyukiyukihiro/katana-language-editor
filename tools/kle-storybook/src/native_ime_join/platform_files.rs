use super::io::{exact_entries, read_and_digest};
use super::schema::ExpectedPlatform;
use super::{KUC_ARTIFACT, KUC_EXPECTATIONS, MANIFEST, PNG, TRANSCRIPT, WINDOW};
use serde::de::DeserializeOwned;
use std::{error::Error, io, path::Path};

const FILES: [&str; 6] = [
    TRANSCRIPT,
    WINDOW,
    KUC_ARTIFACT,
    KUC_EXPECTATIONS,
    PNG,
    MANIFEST,
];

pub(super) struct CheckedFile {
    pub(super) bytes: Vec<u8>,
    pub(super) digest: String,
}

impl CheckedFile {
    fn read(path: &Path, expected: Option<&str>) -> io::Result<Self> {
        let (bytes, digest) = read_and_digest(path, expected)?;
        Ok(Self { bytes, digest })
    }

    pub(super) fn json<T: DeserializeOwned>(&self) -> Result<T, Box<dyn Error>> {
        Ok(serde_json::from_slice(&self.bytes)?)
    }
}

pub(super) struct PlatformFiles {
    pub(super) transcript: CheckedFile,
    pub(super) window: CheckedFile,
    pub(super) artifact: CheckedFile,
    pub(super) expectations: CheckedFile,
    pub(super) png: CheckedFile,
    pub(super) manifest: CheckedFile,
}

impl PlatformFiles {
    pub(super) fn read(path: &Path, expected: Option<&ExpectedPlatform>) -> io::Result<Self> {
        exact_entries(path, &FILES, false)?;
        let read = |name, digest: fn(&ExpectedPlatform) -> &String| {
            CheckedFile::read(
                &path.join(name),
                expected.map(|value| digest(value).as_str()),
            )
        };
        Ok(Self {
            transcript: read(TRANSCRIPT, |value| &value.os_transcript_sha256)?,
            window: read(WINDOW, |value| &value.window_observation_sha256)?,
            artifact: read(KUC_ARTIFACT, |value| &value.kuc_artifact_sha256)?,
            expectations: read(KUC_EXPECTATIONS, |value| &value.kuc_expectations_sha256)?,
            png: read(PNG, |value| &value.png_sha256)?,
            manifest: read(MANIFEST, |value| &value.manifest_sha256)?,
        })
    }

    pub(super) fn into_digests(self) -> ExpectedPlatform {
        ExpectedPlatform {
            kuc_artifact_sha256: self.artifact.digest,
            kuc_expectations_sha256: self.expectations.digest,
            manifest_sha256: self.manifest.digest,
            os_transcript_sha256: self.transcript.digest,
            png_sha256: self.png.digest,
            window_observation_sha256: self.window.digest,
        }
    }
}
