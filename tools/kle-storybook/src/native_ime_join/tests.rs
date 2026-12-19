use super::NativeImeJoin;
use super::checks::{check_events, png_pixels};
use super::io::{exact_entries, lowercase_hex, read_verified};
use super::schema::{TranscriptEvent, WindowInput};
use crate::window::EXPECTED_NATIVE_IME_COMMIT;
use serde_json::json;
use std::{ffi::OsString, fs};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const HASH_LENGTH: usize = 64;
const CHECKOUT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const LEGACY_ARGUMENT_COUNT: usize = 3;

#[test]
fn rejects_non_lowercase_external_hashes() {
    assert!(!lowercase_hex(&"A".repeat(HASH_LENGTH), HASH_LENGTH));
    assert!(!lowercase_hex(&"a".repeat(HASH_LENGTH - 1), HASH_LENGTH));
    assert!(lowercase_hex(&"a".repeat(HASH_LENGTH), HASH_LENGTH));
}

#[test]
fn native_ime_join_cli_rejects_a_bundled_trust_index() -> TestResult {
    let dir = tempfile::tempdir()?;
    let index = dir.path().join("index.json");
    fs::write(&index, "{}")?;
    let error = NativeImeJoin::verify([
        dir.path().as_os_str().into(),
        index.into_os_string(),
        OsString::from("a".repeat(HASH_LENGTH)),
        OsString::from(CHECKOUT),
        OsString::from("2"),
        OsString::from("1"),
    ])
    .err()
    .ok_or("untrusted index unexpectedly passed")?;
    assert!(error.to_string().contains("trusted index must be external"));
    Ok(())
}

#[test]
fn cli_rejects_missing_or_extra_run_identity_fields() -> TestResult {
    let args = ["candidate", "index", "digest", CHECKOUT, "2", "1", "extra"];
    for len in [LEGACY_ARGUMENT_COUNT, args.len()] {
        let error = NativeImeJoin::verify(args[..len].iter().copied().map(OsString::from))
            .err()
            .ok_or("invocation with the wrong arity must fail")?;
        assert_eq!(
            error.to_string(),
            "expected exactly DIRECTORY INDEX SHA256 CHECKOUT_SHA RUN_ID ATTEMPT"
        );
    }
    Ok(())
}

#[test]
fn cli_rejects_noncanonical_run_identity() -> TestResult {
    let temp = tempfile::tempdir()?;
    let candidate = temp.path().join("candidate");
    fs::create_dir(&candidate)?;
    let index = temp.path().join("external.json");
    fs::write(&index, "{}")?;
    for identity in [
        ["short", "2", "1"],
        [CHECKOUT, "0", "1"],
        [CHECKOUT, "2", "01"],
    ] {
        let args = [
            candidate.as_os_str().into(),
            index.as_os_str().into(),
            "digest".into(),
        ];
        let error = NativeImeJoin::verify(args.into_iter().chain(identity.map(OsString::from)))
            .err()
            .ok_or("malformed expected identity must fail before artifact validation")?;
        assert_eq!(error.to_string(), "invalid expected run identity");
    }
    Ok(())
}

#[test]
fn rejects_missing_os_and_digest_substitution() -> TestResult {
    let dir = tempfile::tempdir()?;
    fs::create_dir(dir.path().join("macos"))?;
    fs::create_dir(dir.path().join("windows"))?;
    assert!(exact_entries(dir.path(), &super::PLATFORMS, true).is_err());
    let path = dir.path().join("foreign.json");
    fs::write(&path, "{}")?;
    let error = read_verified(&path, &"a".repeat(HASH_LENGTH))
        .err()
        .ok_or("foreign bytes accepted")?;
    assert!(
        error
            .to_string()
            .contains("external artifact digest mismatch")
    );
    Ok(())
}

#[test]
fn verifies_distinct_preedit_and_commit_batches_and_rejects_order_drift() -> TestResult {
    let input = window_input(12, 13)?;
    let mut transcript = transcript();
    assert_eq!(check_events(&input, &transcript)?, 13);
    assert!(check_events(&window_input(12, 12)?, &transcript).is_err());
    transcript.reverse();
    assert!(check_events(&input, &transcript).is_err());
    Ok(())
}

#[test]
fn verifies_sparse_sequence_and_rejects_repeated_or_zero_sequence() -> TestResult {
    let input = window_input(12, 13)?;
    let mut events = transcript();
    events[0].sequence = 3;
    events[1].sequence = 8;
    assert_eq!(check_events(&input, &events)?, 13);
    for (preedit, commit) in [(0, 8), (3, 3), (8, 3)] {
        events[0].sequence = preedit;
        events[1].sequence = commit;
        let error = check_events(&input, &events)
            .err()
            .ok_or("malformed sequence accepted")?;
        assert!(error.to_string().contains("not strictly increasing"));
    }
    Ok(())
}

#[test]
fn preserves_independent_sequences_across_split_ime_commits() -> TestResult {
    let (first, last) = EXPECTED_NATIVE_IME_COMMIT.split_at('\u{65e5}'.len_utf8());
    let expected = serde_json::from_value::<Vec<TranscriptEvent>>(json!([
        {"kind":"preedit","text":"\u{306b}","sequence":3},
        {"kind":"commit","text":first,"sequence":5},
        {"kind":"commit","text":last,"sequence":12}
    ]))?;
    let input = serde_json::from_value(json!({
        "batches":[
            {"frame":2,"events":[{"type":"preedit","text":"\u{306b}"}]},
            {"frame":4,"events":[{"type":"commit","text":first}]},
            {"frame":5,"events":[{"type":"commit","text":last}]}
        ],
        "committed":EXPECTED_NATIVE_IME_COMMIT,
        "saw_preedit":true
    }))?;
    assert_eq!(check_events(&input, &expected)?, 5);
    Ok(())
}

fn window_input(first: u64, second: u64) -> Result<WindowInput, serde_json::Error> {
    serde_json::from_value(json!({
        "batches": [
            {"frame": first, "events": [{"type": "preedit", "text": "\u{306b}"}]},
            {"frame": second, "events": [{"type": "commit", "text": EXPECTED_NATIVE_IME_COMMIT}]}
        ],
        "committed": EXPECTED_NATIVE_IME_COMMIT,
        "saw_preedit": true,
    }))
}

fn transcript() -> [TranscriptEvent; 2] {
    [
        TranscriptEvent {
            sequence: 1,
            kind: "preedit".into(),
            text: "\u{306b}".into(),
        },
        TranscriptEvent {
            sequence: 2,
            kind: "commit".into(),
            text: EXPECTED_NATIVE_IME_COMMIT.into(),
        },
    ]
}

#[test]
fn rejects_non_png_and_truncated_ihdr() {
    assert!(png_pixels(b"not-png").is_err());
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    png.extend_from_slice(b"\0\0\0\rIHDR");
    assert!(png_pixels(&png).is_err());
}
