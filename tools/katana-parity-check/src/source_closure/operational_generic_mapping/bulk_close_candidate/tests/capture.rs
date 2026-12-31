use super::CASES;
use crate::source_closure::{functional_frame_intake, operational_cli::CliOptions};
use std::{path::Path, process::Command};

const PRODUCER: &str = concat!(
    "functional_input::frame::two_stage_tests::tab_group_media::bulk_close_media::",
    "storybook_actual_kuc_bulk_close_emits_four_independent_three_stage_media_cases"
);

pub(super) fn record(root: &Path) -> Result<(), String> {
    std::fs::create_dir(root).map_err(|error| error.to_string())?;
    let canonical = root.canonicalize().map_err(|error| error.to_string())?;
    capture_frames(&canonical)?;
    for operation in ["emit", "verify"] {
        for case in CASES {
            let path = canonical.join(case.id());
            let options = CliOptions::parse(&[
                "--case".into(),
                case.id().into(),
                "--artifact-dir".into(),
                path.to_str().ok_or("non-UTF8 capture path")?.into(),
                "--operation".into(),
                operation.into(),
            ])?;
            functional_frame_intake::bind_bulk_close(&options)?;
        }
    }
    Ok(())
}

fn capture_frames(root: &Path) -> Result<(), String> {
    /* WHY: 別のテスト順や既存ファイルに依存せず、実際のStorybookでこの検査専用の原本を作る。 */
    let mut command = Command::new(env!("CARGO"));
    command.current_dir(env!("CARGO_MANIFEST_DIR"));
    command.args([
        "test",
        "--offline",
        "--locked",
        "--all-features",
        "-p",
        "kle-storybook",
        "--bin",
        "kle-storybook",
        "--jobs",
        "1",
        "--",
        "--exact",
        PRODUCER,
        "--test-threads=1",
        "--format",
        "pretty",
        "--color",
        "never",
    ]);
    for (case, suffix) in CASES.into_iter().zip(["OTHERS", "ALL", "RIGHT", "LEFT"]) {
        command.env(
            format!("KLE_BULK_CLOSE_{suffix}_EVIDENCE_DIR"),
            root.join(case.id()),
        );
    }
    let output = command.output().map_err(|error| error.to_string())?;
    check_output(output)
}

fn check_output(output: std::process::Output) -> Result<(), String> {
    let raw = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    let expected = format!("test {PRODUCER} ... ok");
    if !output.status.success()
        || raw.lines().filter(|line| *line == expected).count() != 1
        || !raw.lines().any(|line| {
            line.starts_with("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; ")
        })
    {
        let error = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Storybook capture failed: {}\n{raw}\n{error}",
            output.status
        ));
    }
    Ok(())
}
