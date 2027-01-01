use super::{ForwardingManifest, WriterManifest, invalid_data, is_sha256};
use katana_language_editor_egui::KucRootBindingReceipt;
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::BufReader,
    path::Path,
};

pub(super) fn read(
    output: &Path,
    stage: &str,
    receipt: &KucRootBindingReceipt,
) -> Result<WriterManifest, Box<dyn Error>> {
    let path = output.join(format!("{stage}.manifest.json"));
    if !fs::symlink_metadata(&path)?.file_type().is_file() {
        return Err(invalid_data("KUC writer manifest is not a regular file").into());
    }
    let manifest = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    validate(&manifest, output, stage, receipt)?;
    Ok(manifest)
}

fn validate(
    manifest: &WriterManifest,
    output: &Path,
    stage: &str,
    receipt: &KucRootBindingReceipt,
) -> Result<(), Box<dyn Error>> {
    let expected_png = output.join(format!("{stage}.png"));
    let expected_png = expected_png
        .to_str()
        .ok_or_else(|| invalid_data("invalid UTF-8 output path"))?;
    let dimensions = receipt.dimensions();
    if manifest.width == 0
        || manifest.height == 0
        || manifest.width != dimensions.width()
        || manifest.height != dimensions.height()
        || manifest.root_record_hash != receipt.record_hash()
        || manifest.png_path != expected_png
        || !is_sha256(&manifest.root_record_hash)
        || !is_sha256(&manifest.pixel_hash)
        || !is_sha256(&manifest.png_sha256)
        || !is_sha256(receipt.accessibility_snapshot_hash())
    {
        return Err(invalid_data("KUC writer manifest does not match the final receipt").into());
    }
    Ok(())
}

pub(super) fn save(
    output: &Path,
    stage: &str,
    manifest: &ForwardingManifest<'_>,
) -> Result<(), Box<dyn Error>> {
    let path = output.join(format!("{stage}.forwarding.json"));
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    serde_json::to_writer_pretty(&mut file, manifest)?;
    Ok(())
}
