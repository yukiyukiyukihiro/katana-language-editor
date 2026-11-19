use super::{
    ISOLATED_LINUX_ENTRYPOINT, JUSTFILE, LOCKED_HISTORY_MANIFEST, assert_error_contains, mutate,
    sources, validate,
};

const PREPARE_MUTATIONS: &[(&str, &str, &str)] = &[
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
        "if [[ \"$task\" == pre-push-check ]]; then",
        "if [[ \"$task\" == unit-test ]]; then",
        "canonical locked-history fetch block",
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
        "exec xvfb-run --auto-servernum",
        "exec just",
        "followed only by",
    ),
];

#[test]
fn locked_history_rejects_omitted_preparation_fetch() -> Result<(), String> {
    let entrypoint = mutate(ISOLATED_LINUX_ENTRYPOINT, sources::FETCH_COMMAND, "");
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &entrypoint),
        "canonical locked-history fetch block",
    )
}

#[test]
fn locked_history_rejects_noncanonical_prepare_fetch_blocks() -> Result<(), String> {
    for (target, replacement, expected) in PREPARE_MUTATIONS {
        let entrypoint = mutate(ISOLATED_LINUX_ENTRYPOINT, target, replacement);
        assert_error_contains(
            validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &entrypoint),
            expected,
        )?;
    }
    Ok(())
}

#[test]
fn locked_history_rejects_missing_changed_or_displaced_shebang() -> Result<(), String> {
    for replacement in [
        "",
        "#!/bin/sh\n",
        "\n#!/usr/bin/env bash\n",
        "# comment\n#!/usr/bin/env bash\n",
    ] {
        let entrypoint = mutate(
            ISOLATED_LINUX_ENTRYPOINT,
            "#!/usr/bin/env bash\n",
            replacement,
        );
        assert_error_contains(
            validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &entrypoint),
            "physical first line",
        )?;
    }
    Ok(())
}

#[test]
fn locked_history_rejects_missing_evidence_mount_write_check() -> Result<(), String> {
    let entrypoint = mutate(ISOLATED_LINUX_ENTRYPOINT, " && -w /d2-evidence", "");
    assert!(entrypoint.contains("export KLE_D2_LOCAL_EVIDENCE_DIR=/d2-evidence"));
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &entrypoint),
        "canonical preparation prefix",
    )
}

#[test]
fn locked_history_rejects_missing_or_moved_evidence_export() -> Result<(), String> {
    let evidence = "export KLE_D2_LOCAL_EVIDENCE_DIR=/d2-evidence";
    let jobs = "export CARGO_BUILD_JOBS=1";
    let anchor = format!("{evidence}\n{jobs}");
    for replacement in [jobs.to_owned(), format!("{jobs}\n{evidence}")] {
        let entrypoint = mutate(ISOLATED_LINUX_ENTRYPOINT, &anchor, &replacement);
        assert_error_contains(
            validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &entrypoint),
            "canonical preparation prefix",
        )?;
    }
    Ok(())
}

#[test]
fn locked_history_rejects_missing_or_moved_acceptance_mkdir() -> Result<(), String> {
    let mkdir = "mkdir -p /workspace/tmp/acceptance";
    let offline = "export CARGO_NET_OFFLINE=true";
    let anchor = format!("{mkdir}\n{offline}");
    for replacement in [offline.to_owned(), format!("{offline}\n{mkdir}")] {
        let entrypoint = mutate(ISOLATED_LINUX_ENTRYPOINT, &anchor, &replacement);
        assert_error_contains(
            validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &entrypoint),
            "followed only by",
        )?;
    }
    Ok(())
}

#[test]
fn locked_history_rejects_duplicate_fetch_and_bad_execution_order() -> Result<(), String> {
    assert_duplicate_fetch_is_rejected()?;
    assert_fetch_outside_block_is_rejected()?;
    assert_reordered_execution_is_rejected()
}

fn assert_duplicate_fetch_is_rejected() -> Result<(), String> {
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

fn assert_fetch_outside_block_is_rejected() -> Result<(), String> {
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

fn assert_reordered_execution_is_rejected() -> Result<(), String> {
    let exec = "exec xvfb-run --auto-servernum --server-args='-screen 0 1280x1024x24 -nolisten tcp' just JOBS=1 \"$task\"";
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

#[test]
fn locked_history_rejects_valid_false_wrapper_and_duplicate_block() -> Result<(), String> {
    let wrapped = mutate(
        ISOLATED_LINUX_ENTRYPOINT,
        "set -euo pipefail",
        "if false; then\nset -euo pipefail",
    );
    let wrapped = format!("{wrapped}\nfi");
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &wrapped),
        "canonical preparation prefix",
    )?;
    let start = "if [[ \"$stage\" == prepare ]]; then";
    let (_, tail) = ISOLATED_LINUX_ENTRYPOINT
        .split_once(start)
        .ok_or("missing prepare block")?;
    let (body, _) = tail
        .split_once("\nexport CARGO_NET_OFFLINE=true")
        .ok_or("missing offline export")?;
    let duplicated = mutate(
        ISOLATED_LINUX_ENTRYPOINT,
        start,
        &format!("{start}{body}\n{start}"),
    );
    assert_error_contains(
        validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &duplicated),
        "canonical locked-history fetch block",
    )
}

#[test]
fn locked_history_accepts_entrypoint_comments_and_blanks() -> Result<(), String> {
    let mut entrypoint = ISOLATED_LINUX_ENTRYPOINT.to_owned();
    entrypoint = mutate(
        &entrypoint,
        "#!/usr/bin/env bash\n",
        "#!/usr/bin/env bash\n\n# comment after shebang\n",
    );
    for anchor in [
        "set -euo pipefail",
        sources::FETCH_COMMAND,
        "export CARGO_NET_OFFLINE=true",
    ] {
        entrypoint = mutate(
            &entrypoint,
            anchor,
            &format!("\n# contract comment\n{anchor}\n\n"),
        );
    }
    validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &entrypoint)
}

#[test]
fn locked_history_rejects_legacy_reference_mount_contract() -> Result<(), String> {
    for (current, legacy) in [
        (
            "[[ -d /katana && -r /katana/.git ]]",
            "[[ -d /katana-reference && -r /katana-reference/.git ]]",
        ),
        ("awk '$5 == \"/katana\"", "awk '$5 == \"/katana-reference\""),
        ("--seed /katana\n", "--seed /katana-reference\n"),
    ] {
        let legacy_entrypoint = mutate(ISOLATED_LINUX_ENTRYPOINT, current, legacy);
        assert!(legacy_entrypoint.contains(sources::FETCH_COMMAND));
        assert_error_contains(
            validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, &legacy_entrypoint),
            "canonical preparation prefix",
        )?;
    }
    Ok(())
}
