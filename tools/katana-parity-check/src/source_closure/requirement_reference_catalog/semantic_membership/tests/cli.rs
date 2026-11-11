use std::fs;

use super::{args, canonical, expected, input, prepare};
use crate::{
    capability_manifest::capability_manifest_test_fixtures::FixtureBuilder,
    source_closure::{operational_cli::CliOptions, operational_lifecycle::run_cli},
};

#[test]
fn actual_dispatch_roundtrips_all_rows_and_is_exclusive_and_read_only() -> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    prepare(temp.path())?;
    let emit = args(
        "emit-requirement-memberships",
        temp.path(),
        "membership.json",
    );
    run_cli(&emit)?;
    let path = temp.path().join("membership.json");
    let before = fs::read(&path).map_err(|error| error.to_string())?;
    let diagnostic = expected(temp.path())?;
    assert_eq!(diagnostic.references.rows.len(), 145);
    assert_eq!(diagnostic.memberships.len(), 145);
    assert_eq!(canonical(&diagnostic)?, before);
    for (row, memberships) in diagnostic
        .references
        .rows
        .iter()
        .zip(&diagnostic.memberships)
    {
        assert_eq!(row.requirement_id, memberships.requirement_id);
        assert_eq!(row.occurrences.len(), memberships.occurrences.len());
        for (occurrence, membership) in row.occurrences.iter().zip(&memberships.occurrences) {
            assert_eq!(occurrence.ordinal, membership.ordinal);
            assert_eq!(
                occurrence.candidates.len(),
                membership.candidate_identity_sha256.len()
            );
        }
    }
    let mut entries = fs::read_dir(temp.path())
        .map_err(|error| error.to_string())?
        .map(|entry| {
            entry
                .map(|entry| entry.file_name())
                .map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    entries.sort();
    run_cli(&args(
        "validate-requirement-memberships",
        temp.path(),
        "membership.json",
    ))?;
    assert!(run_cli(&emit).is_err());
    assert_eq!(before, fs::read(&path).map_err(|error| error.to_string())?);
    let mut after = fs::read_dir(temp.path())
        .map_err(|error| error.to_string())?
        .map(|entry| {
            entry
                .map(|entry| entry.file_name())
                .map_err(|error| error.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    after.sort();
    assert_eq!(entries, after);
    Ok(())
}

#[test]
fn dispatch_rejects_missing_relative_duplicate_unknown_and_unpaired_inputs() -> Result<(), String> {
    let temp = FixtureBuilder::root()?;
    assert!(temp.path().is_absolute());
    for operation in [
        "emit-requirement-memberships",
        "validate-requirement-memberships",
    ] {
        let mut base = args(operation, temp.path(), "result.json");
        base[2] = temp.path().display().to_string();
        let options = CliOptions::parse(&base[1..])?;
        input::check_options(
            &options,
            if operation == "emit-requirement-memberships" {
                "output"
            } else {
                "catalog"
            },
        )?;
        let mut missing = base.clone();
        missing.drain(1..3);
        let error = run_cli(&missing).err().ok_or("missing SDK accepted")?;
        assert!(error.contains("--katana-repo"));
        let mut unknown = base.clone();
        unknown.extend([
            "--ledger".into(),
            temp.path().join("forged").display().to_string(),
        ]);
        assert!(
            matches!(run_cli(&unknown), Err(error) if error.contains("unknown source-closure option"))
        );
        let mut duplicate = base.clone();
        duplicate.extend([
            "--katana-repo".into(),
            temp.path().join("forged").display().to_string(),
        ]);
        assert!(matches!(run_cli(&duplicate), Err(error) if error.contains("exactly once")));
        let mut relative = base.clone();
        relative[2] = "relative".into();
        assert!(matches!(run_cli(&relative), Err(error) if error.contains("absolute local path")));
        for flag in ["--registry-source", "--registry-archive"] {
            let mut single = base.clone();
            single.extend([
                flag.into(),
                temp.path().join("registry").display().to_string(),
            ]);
            assert!(matches!(run_cli(&single), Err(error) if error.contains("together")));
        }
    }
    Ok(())
}
