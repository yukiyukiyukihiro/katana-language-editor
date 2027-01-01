use crate::source_closure::{
    operational_cli::CliOptions, requirement_reference_catalog::semantic_membership::canonical,
};
use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) struct FixtureInputs(PathBuf);

impl FixtureInputs {
    pub(super) fn record_media(&self) -> Result<PathBuf, String> {
        let path = self.0.join("media");
        super::capture::record(&path)?;
        Ok(path)
    }

    pub(super) fn new(fixture: &canonical::tests::OpenFixture) -> Result<Self, String> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "kle-bulk-close-fixture-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir(&root).map_err(|error| error.to_string())?;
        let inputs = Self(root);
        write_fixture_inputs(&inputs.0, fixture)?;
        Ok(inputs)
    }

    pub(super) fn load(
        &self,
        context: &canonical::ValidationContext,
    ) -> Result<super::super::super::ImmutableMappingInputs, String> {
        let options = CliOptions::parse(&[
            "--input".into(),
            self.0.join("manifest.json").display().to_string(),
            "--source-closure".into(),
            self.0.join("source.json").display().to_string(),
            "--branches".into(),
            self.0.join("branches.json").display().to_string(),
        ])?;
        super::super::super::load_immutable_inputs_with_context(&options, context)
    }
}

impl Drop for FixtureInputs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write_fixture_inputs(
    root: &Path,
    fixture: &canonical::tests::OpenFixture,
) -> Result<(), String> {
    let manifest = fixture.manifest()?;
    let source = fixture.source_bytes.clone();
    let branches = serde_json::to_vec(&fixture.branches).map_err(|error| error.to_string())?;
    std::fs::write(
        root.join("manifest.json"),
        serde_json::to_vec(&manifest).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    std::fs::write(root.join("source.json"), source).map_err(|error| error.to_string())?;
    std::fs::write(root.join("branches.json"), branches).map_err(|error| error.to_string())
}
