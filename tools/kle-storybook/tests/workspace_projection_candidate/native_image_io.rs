use super::TestResult;
use std::{path::Path, process::Command};

pub(super) fn image_path_payload(source: &Path) -> TestResult<Vec<u8>> {
    let path = source.to_str().ok_or("non UTF-8 image source")?;
    let mut url = String::from("file://");
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            use std::fmt::Write;
            write!(&mut url, "%{byte:02X}")?;
        }
    }
    Ok(url.into_bytes())
}

pub(super) fn change_flags(path: &Path, flags: &str) -> TestResult {
    let output = Command::new("/usr/bin/chflags")
        .arg(flags)
        .arg(path)
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "chflags {flags} failed: {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(())
}

pub(super) fn file_flags(path: &Path) -> TestResult<u32> {
    let output = Command::new("/usr/bin/stat")
        .args(["-f", "%f"])
        .arg(path)
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "stat flags failed: {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(std::str::from_utf8(&output.stdout)?.trim().parse()?)
}
