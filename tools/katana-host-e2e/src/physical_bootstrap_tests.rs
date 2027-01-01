use super::*;
use crate::physical_bootstrap_request::{CONFIG_DIR_NAME, TARGET_DIR_NAME};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    root: PathBuf,
    fixed: PathBuf,
    sandbox: PathBuf,
    workspace: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("katana-host-e2e-command-{id}"));
        let fixed = root.join("fixed");
        let sandbox = root.join("sandbox");
        let workspace = root.join("workspace");
        fs::create_dir_all(&fixed).expect("fixed root");
        fs::create_dir_all(&workspace).expect("workspace");
        fs::write(fixed.join("Cargo.toml"), "[workspace]\n").expect("manifest");
        fs::write(workspace.join("fixture.md"), "# fixture\n").expect("markdown");
        Self {
            root,
            fixed,
            sandbox,
            workspace,
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn command_builds_then_launches_the_fixed_katana_binary() {
    let fixture = Fixture::new();
    let request = LaunchRequest::new(&fixture.fixed, &fixture.sandbox, &fixture.workspace)
        .expect("valid request");
    let command = KatanACommand::from_request(&request).expect("command");
    assert_build_invocation(&command, &request);
    assert_build_target_directory(&command, &request);
    assert_launch_binary(&command, &request);
    assert_config_directory(&command, &request);
}

fn assert_build_invocation(command: &KatanACommand, request: &LaunchRequest) {
    assert!(request.workspace_config_path().is_file());
    let build_args: Vec<OsString> = command
        .build_command()
        .get_args()
        .map(OsString::from)
        .collect();
    assert_eq!(build_args[0], "build");
    assert_eq!(build_args[1], "--manifest-path");
    assert_eq!(
        build_args[2],
        request.fixed_katana_root().join("Cargo.toml").as_os_str()
    );
    assert_eq!(build_args[3], "-p");
    assert_eq!(build_args[4], "katana-ui");
    assert_eq!(build_args[5], "--bin");
    assert_eq!(build_args[6], "KatanA");
}

fn assert_build_target_directory(command: &KatanACommand, request: &LaunchRequest) {
    assert_eq!(
        command
            .build_command()
            .get_envs()
            .find(|(key, _)| *key == "CARGO_TARGET_DIR")
            .map(|(_, value)| value.unwrap()),
        Some(
            request
                .execution_sandbox()
                .join(TARGET_DIR_NAME)
                .as_os_str()
        )
    );
}

fn assert_launch_binary(command: &KatanACommand, request: &LaunchRequest) {
    assert_eq!(
        command.command().get_program(),
        request
            .execution_sandbox()
            .join(TARGET_DIR_NAME)
            .join("debug")
            .join(if cfg!(windows) {
                "KatanA.exe"
            } else {
                "KatanA"
            })
    );
}

fn assert_config_directory(command: &KatanACommand, request: &LaunchRequest) {
    assert_eq!(
        command
            .command()
            .get_envs()
            .find(|(key, _)| *key == "KATANA_CONFIG_DIR")
            .map(|(_, value)| value.unwrap()),
        Some(
            request
                .execution_sandbox()
                .join(CONFIG_DIR_NAME)
                .as_os_str()
        )
    );
}
