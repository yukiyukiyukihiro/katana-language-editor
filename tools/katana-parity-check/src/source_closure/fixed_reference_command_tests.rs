use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use super::{
    clone_command, is_git_environment_key, null_device, switch_command,
    validate_fixed_reference_source,
};
use crate::source_closure::operational_input::FIXED_KATANA_REVISION;

fn arguments(command: &Command) -> Vec<&OsStr> {
    command.get_args().collect()
}

fn environment<'a>(command: &'a Command, key: &OsStr) -> Option<Option<&'a OsStr>> {
    command
        .get_envs()
        .find(|(name, _)| environment_key_matches(name, key))
        .map(|(_, value)| value)
}

fn environment_key_matches(left: &OsStr, right: &OsStr) -> bool {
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

fn is_ambient_git_key(key: &OsStr) -> bool {
    key.as_encoded_bytes()
        .get(..b"GIT_".len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"GIT_"))
}

#[test]
fn clone_command_has_fixed_local_source_arguments_and_isolated_environment() {
    let command = clone_command(Path::new("/source"), Path::new("/destination"));
    let args = arguments(&command);
    let expected = [
        "clone",
        "--quiet",
        "--no-checkout",
        "--no-local",
        "--template=",
        "--",
        "/source",
        "/destination",
    ];
    assert_eq!(args, expected.iter().map(OsStr::new).collect::<Vec<_>>());
    assert_isolated_environment(&command);
}

#[test]
fn switch_command_detaches_fixed_revision_with_long_paths_enabled() {
    let command = switch_command(Path::new("/destination"));
    let args = arguments(&command);
    let expected = [
        "-c",
        "core.longpaths=true",
        "-C",
        "/destination",
        "switch",
        "--quiet",
        "--detach",
        FIXED_KATANA_REVISION,
    ];
    assert_eq!(args, expected.iter().map(OsStr::new).collect::<Vec<_>>());
    assert_isolated_environment(&command);
}

fn assert_isolated_environment(command: &Command) {
    assert_fixed_git_environment(command);
    assert_removed_git_environment(command);
}

fn assert_fixed_git_environment(command: &Command) {
    assert_eq!(
        environment(command, OsStr::new("GIT_CONFIG_NOSYSTEM")),
        Some(Some(OsStr::new("1")))
    );
    assert_eq!(
        environment(command, OsStr::new("GIT_CONFIG_GLOBAL")),
        Some(Some(OsStr::new(null_device())))
    );
    assert_eq!(
        environment(command, OsStr::new("GIT_CONFIG_SYSTEM")),
        Some(Some(OsStr::new(null_device())))
    );
    assert_eq!(
        environment(command, OsStr::new("GIT_NO_REPLACE_OBJECTS")),
        Some(Some(OsStr::new("1")))
    );
    assert_eq!(
        environment(command, OsStr::new("GIT_OPTIONAL_LOCKS")),
        Some(Some(OsStr::new("0")))
    );
    assert_eq!(
        environment(command, OsStr::new("GIT_TERMINAL_PROMPT")),
        Some(Some(OsStr::new("0")))
    );
}

fn assert_removed_git_environment(command: &Command) {
    for key in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
        "GIT_CONFIG_COUNT",
    ] {
        assert_eq!(
            environment(command, OsStr::new(key)),
            Some(None),
            "{key} must be removed"
        );
    }
    assert_eq!(
        environment(command, OsStr::new("GIT_CONFIG_PARAMETERS")),
        Some(None)
    );
    assert_eq!(environment(command, OsStr::new("GIT_TRACE")), Some(None));
}

#[test]
fn environment_checks_do_not_depend_on_process_environment_mutation() {
    let command = clone_command(Path::new("source"), Path::new("destination"));
    let preserved = [
        "GIT_CONFIG_NOSYSTEM",
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_SYSTEM",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_OPTIONAL_LOCKS",
        "GIT_TERMINAL_PROMPT",
    ];
    for (key, _) in std::env::vars_os().filter(|(key, _)| is_ambient_git_key(key)) {
        let is_preserved = preserved
            .iter()
            .any(|allowed| environment_key_matches(&key, OsStr::new(allowed)));
        if !is_preserved {
            assert_eq!(environment(&command, &key), Some(None));
        }
    }
}

#[cfg(test)]
#[path = "fixed_reference_environment_tests.rs"]
mod environment_tests;

#[test]
fn git_environment_prefix_matching_is_ascii_case_insensitive() {
    for key in ["GIT_DIR", "Git_Config_Count", "gIt_Ssh_Command"] {
        assert!(is_git_environment_key(OsStr::new(key)));
    }
    for key in ["GIT", "GITX_TRACE", "OTHER_GIT_TRACE"] {
        assert!(!is_git_environment_key(OsStr::new(key)));
    }
}

#[cfg(unix)]
#[test]
fn git_environment_prefix_matching_accepts_non_utf8_suffixes() {
    use std::os::unix::ffi::OsStrExt;

    assert!(is_git_environment_key(OsStr::from_bytes(b"Git_\xff")));
    assert!(!is_git_environment_key(OsStr::from_bytes(b"NOPE\xff")));
}

#[test]
fn source_path_validation_accepts_existing_directories_and_rejects_nonlocal_inputs() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(validate_fixed_reference_source(manifest), Ok(()));
    assert!(validate_fixed_reference_source(Path::new("/definitely/missing/source")).is_err());
    assert!(validate_fixed_reference_source(Path::new("https://example.invalid/repo")).is_err());
    assert!(validate_fixed_reference_source(Path::new("--upload-pack=command")).is_err());
}
