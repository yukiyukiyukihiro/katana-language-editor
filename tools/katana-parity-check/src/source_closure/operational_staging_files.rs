use std::fs;
use std::path::{Path, PathBuf};

use super::reject_symlink;

pub(super) fn files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut result = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        reject_symlink(&dir)?;
        for entry in fs::read_dir(&dir)
            .map_err(|error| format!("failed to enumerate raw evidence: {error}"))?
        {
            let entry = entry.map_err(|error| format!("failed to read raw evidence: {error}"))?;
            let path = entry.path();
            reject_symlink(&path)?;
            collect_file_entry(path, &mut pending, &mut result)?;
        }
    }
    result.sort();
    Ok(result)
}

fn collect_file_entry(
    path: PathBuf,
    pending: &mut Vec<PathBuf>,
    result: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if path.is_dir() {
        pending.push(path);
        return Ok(());
    }
    if path.is_file() {
        result.push(path);
        return Ok(());
    }
    Err("special file in raw evidence".into())
}
