use super::{ENV_KEYS, NativeCredentials, validate};
use std::collections::BTreeMap;

pub(crate) const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
pub(crate) const RUN_ID: u64 = 123;
pub(crate) const RUN_ATTEMPT: u64 = 2;

pub(super) fn environment() -> BTreeMap<String, String> {
    [
        ("GITHUB_ACTIONS", "true"),
        (
            "GITHUB_REPOSITORY",
            "yukiyukiyukihiro/katana-language-editor",
        ),
        ("GITHUB_RUN_ID", "123"),
        ("GITHUB_RUN_ATTEMPT", "2"),
        ("RUNNER_OS", "macOS"),
        ("RUNNER_ENVIRONMENT", "github-hosted"),
        ("RUNNER_TEMP", "/runner-temp"),
        ("KLE_D2_NATIVE_ISOLATED", "1"),
        ("KLE_D2_NATIVE_RUNNER_OS", "macOS"),
        ("KLE_D2_NATIVE_RUNNER_ENVIRONMENT", "github-hosted"),
        ("KLE_D2_NATIVE_STEP", "native-copy"),
        ("KLE_D2_NATIVE_EXPECTED_SHA", SHA),
        (
            "KLE_D2_NATIVE_LOCK_PATH",
            "/runner-temp/kle-d2-native-clipboard.lock",
        ),
        (
            "KLE_D2_NATIVE_FRAME_RECEIPT",
            "/runner-temp/session-nonce/frames.json",
        ),
        ("KLE_D2_NATIVE_SESSION_TOKEN", "session-nonce"),
    ]
    .map(|(key, value)| (key.into(), value.into()))
    .into()
}

impl NativeCredentials {
    pub(crate) fn fixture() -> Self {
        Self {
            run_id: RUN_ID,
            run_attempt: RUN_ATTEMPT,
            checkout_sha: SHA.into(),
            runner_temp: "/runner-temp".into(),
            lock_path: "/runner-temp/kle-d2-native-clipboard.lock".into(),
            receipt_path: "/runner-temp/session-nonce/frames.json".into(),
            session_token: "session-nonce".into(),
        }
    }
}

#[test]
fn d2_native_policy_accepts_complete_synthetic_qualification_without_io() {
    let env = environment();
    assert_eq!(env.len(), ENV_KEYS.len());
    assert_eq!(
        validate(&env, SHA, "macos"),
        Ok(NativeCredentials::fixture())
    );
}

#[test]
fn d2_native_policy_rejects_every_missing_qualification_without_env_mutation() {
    for key in ENV_KEYS {
        let mut env = environment();
        env.remove(key);
        assert!(validate(&env, SHA, "macos").is_err(), "missing {key}");
    }
}

#[test]
fn d2_native_policy_rejects_wrong_markers_platform_and_checkout() {
    for key in [
        "GITHUB_ACTIONS",
        "GITHUB_REPOSITORY",
        "RUNNER_OS",
        "RUNNER_ENVIRONMENT",
        "KLE_D2_NATIVE_ISOLATED",
        "KLE_D2_NATIVE_RUNNER_OS",
        "KLE_D2_NATIVE_RUNNER_ENVIRONMENT",
        "KLE_D2_NATIVE_STEP",
        "KLE_D2_NATIVE_EXPECTED_SHA",
    ] {
        let mut env = environment();
        env.insert(key.into(), "wrong".into());
        assert!(validate(&env, SHA, "macos").is_err());
    }
    let mut renamed = environment();
    renamed.insert(
        "GITHUB_REPOSITORY".into(),
        "HiroyukiFuruno/katana-language-editor".into(),
    );
    assert!(validate(&renamed, SHA, "macos").is_err());
    assert!(validate(&environment(), SHA, "linux").is_err());
    assert!(validate(&environment(), "different checkout", "macos").is_err());
}

#[test]
fn d2_native_policy_rejects_invalid_run_numbers_and_unbound_paths() {
    for key in ["GITHUB_RUN_ID", "GITHUB_RUN_ATTEMPT"] {
        for value in ["0", "-1", "1.5", "true", "18446744073709551616"] {
            let mut env = environment();
            env.insert(key.into(), value.into());
            assert!(validate(&env, SHA, "macos").is_err());
        }
    }
    for (key, value) in [
        ("RUNNER_TEMP", "relative"),
        ("KLE_D2_NATIVE_SESSION_TOKEN", "../escape"),
        ("KLE_D2_NATIVE_FRAME_RECEIPT", "/elsewhere/frames.json"),
        ("KLE_D2_NATIVE_LOCK_PATH", "/runner-temp/other.lock"),
    ] {
        let mut env = environment();
        env.insert(key.into(), value.into());
        assert!(validate(&env, SHA, "macos").is_err());
    }
}
