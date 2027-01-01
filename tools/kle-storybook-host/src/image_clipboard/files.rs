use std::path::{Path, PathBuf};

use super::{ClipboardImagePayload, payload_error};
use crate::ClipboardError;

pub(crate) struct ImageFileTypes;

impl ImageFileTypes {
    pub(crate) const EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

    pub(crate) fn extension(path: &Path) -> Option<&'static str> {
        let extension = path.extension()?.to_str()?;
        Self::EXTENSIONS
            .into_iter()
            .find(|allowed| extension.eq_ignore_ascii_case(allowed))
    }
}

pub(super) fn from_paths(
    paths: &[PathBuf],
) -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    let Some((path, extension)) = paths
        .iter()
        .find_map(|path| ImageFileTypes::extension(path).map(|extension| (path, extension)))
    else {
        return Ok(None);
    };
    let bytes = std::fs::read(path)
        .map_err(|error| payload_error(format!("image file {}: {error}", path.display())))?;
    Ok(Some(ClipboardImagePayload {
        bytes: bytes.into(),
        extension,
    }))
}

fn file_url_path(line: &str) -> Option<PathBuf> {
    let path = line.trim().strip_prefix("file://")?;
    let path = match path.strip_prefix("localhost") {
        Some(local_path) => local_path,
        None => path,
    };
    Some(PathBuf::from(
        percent_encoding::percent_decode_str(path)
            .decode_utf8_lossy()
            .into_owned(),
    ))
}

pub(super) fn first_image_url(text: &str) -> Option<PathBuf> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(file_url_path)
        .find(|path| ImageFileTypes::extension(path).is_some())
}

pub(super) fn is_image_url_request(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let is_image =
        |line| file_url_path(line).is_some_and(|path| ImageFileTypes::extension(&path).is_some());
    lines.next().is_some_and(is_image) && lines.all(is_image)
}

pub(super) fn from_urls(text: &str) -> Result<Option<ClipboardImagePayload>, ClipboardError> {
    match first_image_url(text) {
        Some(path) => from_paths(&[path]),
        None => Ok(None),
    }
}
