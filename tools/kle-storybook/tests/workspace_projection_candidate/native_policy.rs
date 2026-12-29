use std::{collections::BTreeMap, path::PathBuf};

pub(super) const NATIVE_QNAME: &str =
    "positive::v2_p2_distinct_copy_frames_use_real_clipboard_and_readback";
pub(super) const LOCK_SCHEMA: &str = "kle.d2.native-copy.lock.v1";
pub(super) const FRAME_SCHEMA: &str = "kle.d2.native-copy.frames.v1";
pub(super) const LOCK_LEAF: &str = "kle-d2-native-clipboard.lock";
pub(super) const RECEIPT_LEAF: &str = "frames.json";
const SHA_LENGTH: usize = 40;
pub(super) const ENV_KEYS: [&str; 15] = [
    "GITHUB_ACTIONS",
    "GITHUB_REPOSITORY",
    "GITHUB_RUN_ID",
    "GITHUB_RUN_ATTEMPT",
    "RUNNER_OS",
    "RUNNER_ENVIRONMENT",
    "RUNNER_TEMP",
    "KLE_D2_NATIVE_ISOLATED",
    "KLE_D2_NATIVE_RUNNER_OS",
    "KLE_D2_NATIVE_RUNNER_ENVIRONMENT",
    "KLE_D2_NATIVE_STEP",
    "KLE_D2_NATIVE_EXPECTED_SHA",
    "KLE_D2_NATIVE_LOCK_PATH",
    "KLE_D2_NATIVE_FRAME_RECEIPT",
    "KLE_D2_NATIVE_SESSION_TOKEN",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct NativeCredentials {
    pub run_id: u64,
    pub run_attempt: u64,
    pub checkout_sha: String,
    pub runner_temp: PathBuf,
    pub lock_path: PathBuf,
    pub receipt_path: PathBuf,
    pub session_token: String,
}

type Environment = BTreeMap<String, String>;

pub(super) fn validate(
    env: &Environment,
    checkout_sha: &str,
    platform: &str,
) -> Result<NativeCredentials, String> {
    if platform != "macos" {
        return Err("native platform is not macOS".into());
    }
    validate_markers(env)?;
    let expected = value(env, "KLE_D2_NATIVE_EXPECTED_SHA")?;
    if expected.len() != SHA_LENGTH
        || !expected.bytes().all(|b| b.is_ascii_hexdigit())
        || expected != checkout_sha
    {
        return Err("native checkout SHA mismatch".into());
    }
    let credentials = NativeCredentials {
        run_id: positive(env, "GITHUB_RUN_ID")?,
        run_attempt: positive(env, "GITHUB_RUN_ATTEMPT")?,
        checkout_sha: expected.to_owned(),
        runner_temp: value(env, "RUNNER_TEMP")?.into(),
        lock_path: value(env, "KLE_D2_NATIVE_LOCK_PATH")?.into(),
        receipt_path: value(env, "KLE_D2_NATIVE_FRAME_RECEIPT")?.into(),
        session_token: value(env, "KLE_D2_NATIVE_SESSION_TOKEN")?.to_owned(),
    };
    validate_paths(&credentials)?;
    Ok(credentials)
}

fn validate_markers(env: &Environment) -> Result<(), String> {
    let repository = env!("CARGO_PKG_REPOSITORY")
        .strip_prefix("https://github.com/")
        .ok_or("expected a GitHub repository URL")?;
    for (key, expected) in [
        ("GITHUB_ACTIONS", "true"),
        ("GITHUB_REPOSITORY", repository),
        ("RUNNER_OS", "macOS"),
        ("RUNNER_ENVIRONMENT", "github-hosted"),
        ("KLE_D2_NATIVE_ISOLATED", "1"),
        ("KLE_D2_NATIVE_RUNNER_OS", "macOS"),
        ("KLE_D2_NATIVE_RUNNER_ENVIRONMENT", "github-hosted"),
        ("KLE_D2_NATIVE_STEP", "native-copy"),
    ] {
        if value(env, key)? != expected {
            return Err(format!("native qualification rejected {key}"));
        }
    }
    Ok(())
}

fn value<'a>(env: &'a Environment, key: &str) -> Result<&'a str, String> {
    env.get(key)
        .filter(|value| !value.is_empty())
        .map(String::as_str)
        .ok_or_else(|| format!("native qualification missing {key}"))
}

fn positive(env: &Environment, key: &str) -> Result<u64, String> {
    let text = value(env, key)?;
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("invalid {key}"));
    }
    match text.parse::<u64>() {
        Ok(value) if value > 0 => Ok(value),
        Ok(_) => Err(format!("invalid {key}")),
        Err(error) => Err(format!("invalid {key}: {error}")),
    }
}

fn validate_paths(c: &NativeCredentials) -> Result<(), String> {
    let root = c
        .runner_temp
        .to_str()
        .ok_or("runner temp is not UTF-8")?
        .trim_end_matches('/');
    let lock = format!("{root}/{LOCK_LEAF}");
    let receipt = format!("{root}/{}/{RECEIPT_LEAF}", c.session_token);
    if !root.starts_with('/')
        || root.split('/').any(|part| matches!(part, "." | ".."))
        || c.session_token.is_empty()
        || c.session_token == "."
        || c.session_token == ".."
        || c.session_token.contains(['/', '\\', '\0'])
        || c.lock_path.to_str() != Some(lock.as_str())
        || c.receipt_path.to_str() != Some(receipt.as_str())
    {
        return Err("native lock/receipt/session path mismatch".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "native_policy_tests.rs"]
pub(super) mod tests;
