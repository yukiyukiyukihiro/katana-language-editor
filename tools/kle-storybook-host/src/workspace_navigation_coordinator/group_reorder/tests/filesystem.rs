use super::TestResult;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, PartialEq, Eq)]
pub enum FileState {
    Missing,
    Directory,
    Bytes(Vec<u8>),
}

pub(super) fn observe(paths: &[PathBuf; 3]) -> Result<Vec<FileState>, String> {
    paths.iter().map(|path| read_state(path)).collect()
}

fn read_state(path: &Path) -> Result<FileState, String> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_dir() => Ok(FileState::Directory),
        Ok(_) => fs::read(path)
            .map(FileState::Bytes)
            .map_err(|e| e.to_string()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(FileState::Missing),
        Err(error) => Err(error.to_string()),
    }
}

pub(super) fn read_json(path: &std::path::Path) -> TestResult<serde_json::Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
