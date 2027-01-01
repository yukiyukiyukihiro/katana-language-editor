use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{error::Error, fs, io, path::Path};

pub(crate) struct ArtifactIntegrity;

impl ArtifactIntegrity {
    pub(crate) fn verify(directory: &Path, stage: &str) -> Result<(), Box<dyn Error>> {
        let png = directory.join(format!("{stage}.png"));
        if !fs::symlink_metadata(&png)?.file_type().is_file() {
            return Err(
                io::Error::new(io::ErrorKind::InvalidData, "PNG is not a regular file").into(),
            );
        }
        let hash = Sha256::digest(fs::read(png)?);
        let actual = hash
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        for extension in ["manifest.json", "forwarding.json"] {
            let path = directory.join(format!("{stage}.{extension}"));
            let record: Value = serde_json::from_slice(&fs::read(path)?)?;
            if record["png_sha256"].as_str() != Some(actual.as_str()) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "actual PNG bytes differ from the recorded SHA-256",
                )
                .into());
            }
        }
        Ok(())
    }
}
