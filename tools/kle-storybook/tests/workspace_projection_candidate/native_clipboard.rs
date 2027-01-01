use super::TestResult;
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub(super) fn seed(sentinel: &[u8]) -> TestResult<bool> {
    let mut child = Command::new("/usr/bin/pbcopy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let written = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(sentinel),
        None => Err(std::io::Error::other("pbcopy stdin unavailable")),
    };
    let status = child.wait()?;
    written?;
    if !status.success() {
        return Err("pbcopy failed".into());
    }
    matches(sentinel)
}

pub(super) fn matches(expected: &[u8]) -> TestResult<bool> {
    let output = Command::new("/usr/bin/pbpaste")
        .stderr(Stdio::null())
        .output()?;
    if !output.status.success() {
        return Err("pbpaste failed".into());
    }
    /* WHY: 不一致時も未知clipboardのbytesを診断出力へ露出させない。 */
    Ok(output.stdout == expected)
}
