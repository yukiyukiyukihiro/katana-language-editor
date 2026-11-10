use super::SaveFailure;
use std::{fs, path::Path};

pub(super) fn prepare(path: &Path, skip_existing: bool) -> Result<(), SaveFailure> {
    if let Some(parent) = path.parent()
        && (!skip_existing || !parent.exists())
    {
        fs::create_dir_all(parent).map_err(|source| SaveFailure::Io {
            path: parent.to_owned(),
            source,
        })?;
    }
    Ok(())
}

pub(super) fn write(path: &Path, json: &str) -> Result<(), SaveFailure> {
    fs::write(path, json).map_err(|source| SaveFailure::Io {
        path: path.to_owned(),
        source,
    })
}
