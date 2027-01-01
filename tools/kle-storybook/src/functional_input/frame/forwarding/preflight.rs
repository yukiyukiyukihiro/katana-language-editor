use std::{
    fs::{self, OpenOptions},
    io,
    path::Path,
};

const OUTPUTS: [&str; 3] = ["png", "manifest.json", "forwarding.json"];

pub(in crate::functional_input::frame) fn prepare(output: &Path, stage: &str) -> io::Result<()> {
    super::validate_stage(stage)?;
    match fs::symlink_metadata(output) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err(invalid_input("media output root must not be a symlink"));
        }
        Ok(metadata) if metadata.is_dir() => {}
        /* WHY: 出力先を置換せず、KUC writer自身の型付き作成失敗を保持する。 */
        Ok(metadata) if metadata.is_file() => return Ok(()),
        Ok(_) => return Err(invalid_input("media output root is not a directory")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::create_dir_all(output)?,
        Err(error) => return Err(error),
    }

    let metadata = fs::symlink_metadata(output)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(invalid_input("media output root is not a real directory"));
    }
    ensure_unoccupied(output, stage)?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join(format!("{stage}.claim")))?;
    ensure_unoccupied(output, stage)
}

fn ensure_unoccupied(output: &Path, stage: &str) -> io::Result<()> {
    for extension in OUTPUTS {
        match fs::symlink_metadata(output.join(format!("{stage}.{extension}"))) {
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "media stage is occupied",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn invalid_input(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}
