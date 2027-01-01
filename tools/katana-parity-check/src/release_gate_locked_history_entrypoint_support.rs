use super::{
    ISOLATED_LINUX_ENTRYPOINT, JUSTFILE, LOCKED_HISTORY_MANIFEST, assert_error_contains, mutate,
    sources, validate,
};

pub(super) const PREPARE_MUTATIONS: &[(&str, &str, &str)] = &[
    (
        "if [[ \"$stage\" == prepare ]]; then",
        "if [[ \"$stage\" == test ]]; then",
        "canonical locked-history fetch block",
    ),
    (
        "if [[ \"$stage\" == prepare ]]; then",
        "if [[ \"$stage\" == prepare && \"$task\" == unit-test ]]; then",
        "canonical locked-history fetch block",
    ),
    (
        "    if [[ \"$task\" == pre-push-check ]]; then",
        "    if [[ \"$task\" == unit-test ]]; then",
        "canonical locked-history fetch block",
    ),
    (
        "export RUSTY_V8_ARCHIVE_SHA256",
        "",
        "canonical preparation prefix",
    ),
    (
        "oracle_v8.py \"$stage\"",
        "oracle_v8.py prepare",
        "canonical preparation prefix",
    ),
    (
        "if [[ \"$stage\" == prepare ]]; then",
        "if false; then\nif [[ \"$stage\" == prepare ]]; then",
        "canonical preparation prefix",
    ),
    (
        "[[ -d /workspace && -r /workspace/.git ]]",
        "exit 0\n[[ -d /workspace && -r /workspace/.git ]]",
        "canonical preparation prefix",
    ),
    (
        sources::FETCH_COMMAND,
        "cargo fetch --locked --manifest-path /workspace/tools/katana-authoring-oracle/history-locked/Cargo.toml || true",
        "canonical locked-history fetch block",
    ),
    (
        "export CARGO_NET_OFFLINE=true",
        "export CARGO_NET_OFFLINE=false",
        "followed only by",
    ),
    (
        "bash /workspace/scripts/testing/isolated-linux/with-dependency-cache.sh just",
        "just",
        "followed only by",
    ),
    (
        "exec xvfb-run --auto-servernum",
        "exec just",
        "followed only by",
    ),
];

pub(super) fn reject_duplicate_fetch() -> Result<(), String> {
    let fetch_end = format!("    {}\n    fi", sources::FETCH_COMMAND);
    let duplicate = mutate(
        ISOLATED_LINUX_ENTRYPOINT,
        &fetch_end,
        &format!(
            "    {}\n    {}\n    fi",
            sources::FETCH_COMMAND,
            sources::FETCH_COMMAND
        ),
    );
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &duplicate),
        "canonical locked-history fetch block",
    )?;
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &duplicate),
        "canonical locked-history fetch block",
    )
}

pub(super) fn reject_fetch_outside_block() -> Result<(), String> {
    let outside_copy = mutate(
        ISOLATED_LINUX_ENTRYPOINT,
        "export CARGO_NET_OFFLINE=true",
        &format!("{}\nexport CARGO_NET_OFFLINE=true", sources::FETCH_COMMAND),
    );
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &outside_copy),
        "canonical locked-history fetch block",
    )?;
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &outside_copy),
        "canonical locked-history fetch block",
    )
}

pub(super) fn reject_reordered_execution() -> Result<(), String> {
    let exec = sources::FINAL_EXEC;
    let after_exec = mutate(
        ISOLATED_LINUX_ENTRYPOINT,
        &format!("export CARGO_NET_OFFLINE=true\n{exec}"),
        &format!("{exec}\nexport CARGO_NET_OFFLINE=true"),
    );
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &after_exec),
        "followed only by",
    )
}
