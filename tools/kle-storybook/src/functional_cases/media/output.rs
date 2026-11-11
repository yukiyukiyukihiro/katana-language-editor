use super::MediaResult;
use crate::functional_input::InputFailure;
use katana_ui_core::egui::{
    MotionArtifactWriter, OpaqueMotionReceiptSequence, OpaqueRootArtifactReceipt,
    VariableViewportMotionArtifact,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) struct MediaOutput {
    directory: PathBuf,
    sequence: OpaqueMotionReceiptSequence,
}

impl MediaOutput {
    pub(super) fn new(path: &Path, workspace: &Path) -> MediaResult<Self> {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let parent = fs::canonicalize(parent)?;
        if parent.starts_with(workspace) {
            return Err(InputFailure::Observation("media output overlaps workspace").into());
        }
        let name = path
            .file_name()
            .ok_or(InputFailure::Observation("media output has no name"))?;
        let directory = parent.join(name);
        fs::create_dir(&directory)?;
        Ok(Self {
            directory,
            sequence: OpaqueMotionReceiptSequence::new(),
        })
    }

    pub(super) fn directory(&self) -> &Path {
        &self.directory
    }

    pub(super) fn next_stage(&self) -> MediaResult<String> {
        let stage = format!("frame-{:03}", self.sequence.len());
        for extension in ["claim", "png", "manifest.json", "forwarding.json"] {
            match fs::symlink_metadata(self.directory.join(format!("{stage}.{extension}"))) {
                Ok(_) => return Err(InputFailure::Observation("media stage is occupied").into()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(stage)
    }

    pub(super) fn push(&mut self, stage: &str, receipt: OpaqueRootArtifactReceipt) -> MediaResult {
        self.sequence.push(stage, receipt)?;
        Ok(())
    }

    pub(super) fn finish(self) -> MediaResult<VariableViewportMotionArtifact> {
        Ok(MotionArtifactWriter::new()
            .write_opaque_variable_viewport(&self.sequence, &self.directory)?)
    }
}
