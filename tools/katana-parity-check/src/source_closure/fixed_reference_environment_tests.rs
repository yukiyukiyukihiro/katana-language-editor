use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Output;

use super::super::clone_command;
use crate::system::ProcessService;

const CHILD_MODE: &str = "KPC_FIXED_REFERENCE_ENV_CHILD";
const CHILD_MODE_VALUE: &str = "verify-injected-git-environment";

fn injected_environment() -> Vec<(OsString, OsString)> {
    let environment = vec![
        ("GIT_TRACE2_CUSTOM".into(), "trace2-value".into()),
        ("Git_Ssh_Command".into(), "ssh-command-value".into()),
        ("GIT_UNKNOWN_PRIVATE_KEY".into(), "private-key-value".into()),
    ];
    #[cfg(unix)]
    let environment = {
        use std::os::unix::ffi::OsStringExt;

        let mut environment = environment;
        environment.push((
            OsString::from_vec(b"GIT_\xff_PRIVATE".to_vec()),
            "non-utf8".into(),
        ));
        environment
    };
    environment
}

fn full_test_name() -> String {
    let path = module_path!();
    let without_crate = path.split_once("::").map_or(path, |(_, rest)| rest);
    format!("{without_crate}::ambient_git_environment_is_removed_in_child_process")
}

fn run_child() -> Result<Output, String> {
    let executable = std::env::current_exe()
        .map_err(|error| format!("could not locate current test executable: {error}"))?;
    let mut command = ProcessService::create_command(executable);
    command
        .args([
            "--exact",
            &full_test_name(),
            "--test-threads=1",
            "--nocapture",
        ])
        .env(CHILD_MODE, CHILD_MODE_VALUE);
    for (key, value) in injected_environment() {
        command.env(key, value);
    }
    command
        .output()
        .map_err(|error| format!("could not start child test process: {error}"))
}

fn output_text(output: &Output) -> String {
    format!(
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn same_environment_key(left: &OsStr, right: &OsStr) -> bool {
    #[cfg(windows)]
    {
        left.as_encoded_bytes()
            .eq_ignore_ascii_case(right.as_encoded_bytes())
    }
    #[cfg(not(windows))]
    {
        left == right
    }
}

fn verify_child_environment(injected: &[(OsString, OsString)]) -> Result<(), String> {
    for (key, value) in injected {
        if std::env::var_os(key).as_deref() != Some(value.as_os_str()) {
            return Err(format!("child did not receive injected {key:?}"));
        }
    }

    let command = clone_command(Path::new("source"), Path::new("destination"));
    for (key, _) in injected {
        let removal = command
            .get_envs()
            .find(|(command_key, _)| same_environment_key(command_key, key));
        if removal.map(|(_, value)| value).is_none() {
            return Err(format!("clone command omitted injected key {key:?}"));
        }
        if removal.is_some_and(|(_, value)| value.is_some()) {
            return Err(format!("clone command retained injected value for {key:?}"));
        }
    }
    Ok(())
}

fn verify_child_output(output: &Output, expected_test_name: &str) -> Result<(), String> {
    let rendered = output_text(output);
    if !output.status.success() {
        return Err(format!("child test exited unsuccessfully: {rendered}"));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let expected_lines = [
        "running 1 test".to_owned(),
        format!("test {expected_test_name} ... ok"),
        "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured;".to_owned(),
    ];
    if !expected_lines
        .iter()
        .all(|expected| stdout.lines().any(|line| line.starts_with(expected)))
    {
        return Err(format!(
            "child did not run exactly the expected test: {rendered}"
        ));
    }
    Ok(())
}

#[test]
fn ambient_git_environment_is_removed_in_child_process() -> Result<(), String> {
    if std::env::var_os(CHILD_MODE).as_deref() == Some(OsStr::new(CHILD_MODE_VALUE)) {
        let injected = injected_environment();
        return verify_child_environment(&injected);
    }

    let injected = injected_environment();
    let parent_before = injected
        .iter()
        .map(|(key, _)| (key.clone(), std::env::var_os(key)))
        .collect::<Vec<_>>();
    let output = run_child()?;
    for (key, before) in parent_before {
        if std::env::var_os(&key) != before {
            return Err(format!("parent environment changed for {key:?}"));
        }
    }
    verify_child_output(&output, &full_test_name())
}
