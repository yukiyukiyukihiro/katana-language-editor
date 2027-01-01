use super::{InlineRenameDelivery, group_id};
use crate::{DocumentSelectionOutcome, GroupDocumentCreateReport, SaveOutcome};
use std::path::{Path, PathBuf};

#[path = "tests/fixed_fixture.rs"]
mod fixed_fixture;
#[path = "tests/fixed_oracle.rs"]
mod fixed_oracle;
use fixed_fixture::FixedFixture;
type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn i5_timestamp_integer_edges_are_not_normalized() {
    for (timestamp, expected) in [
        (i64::MIN, "group_-9223372036854775808"),
        (-1, "group_-1"),
        (0, "group_0"),
        (1, "group_1"),
        (i64::MAX, "group_9223372036854775807"),
    ] {
        assert_eq!(group_id(timestamp), expected);
        assert_eq!(group_id(timestamp), group_id(timestamp));
    }
}

#[test]
fn i5_fixed_timestamp_duplicates_append_and_persist_without_collision_repair() -> TestResult {
    let mut f = FixedFixture::new()?;
    let member = f.path("missing.md");
    let mut expanded = Vec::new();
    for timestamp in [i64::MIN, -1, 0, 1, i64::MAX, 0] {
        fixed_edge(&mut f, timestamp, &member, &expanded)?;
        expanded = fixed_oracle::ancestors(&member);
    }
    let other = f.path("other-missing.md");
    check_dispatch(f.create(0, other.clone()))?;
    assert_eq!(
        f.groups
            .groups()
            .iter()
            .map(|g| g.id.as_str())
            .collect::<Vec<_>>(),
        ["group_0", "group_0"]
    );
    f.assert_disk(fixed_oracle::duplicate(&member, &other, &expanded))?;
    f.close()?;
    FixedFixture::check_rich_snapshot()
}

fn fixed_edge(
    f: &mut FixedFixture,
    timestamp: i64,
    member: &Path,
    expanded: &[PathBuf],
) -> TestResult {
    let member = member.to_path_buf();
    let report = f.create(timestamp, member.clone());
    assert_eq!(report.group_id, group_id(timestamp));
    assert_eq!(
        report.inline_rename,
        InlineRenameDelivery::Undelivered {
            group_id: group_id(timestamp),
        }
    );
    assert_eq!(report.dispatch.to_open, vec![member.clone()]);
    assert!(report.dispatch.enqueued.is_empty());
    check_dispatch(report)?;
    assert_eq!(f.groups.groups().len(), 1);
    assert_eq!(f.groups.groups()[0].id, group_id(timestamp));
    f.assert_disk(fixed_oracle::single(timestamp, &member, expanded))
}

fn check_dispatch(report: GroupDocumentCreateReport) -> TestResult {
    let first = report.dispatch.first.ok_or("first")?;
    assert!(matches!(
        first.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(_error)
    ));
    assert!(first.append_save.is_none());
    let save = report.dispatch.save_before_open?;
    assert_eq!(save.attempts.len(), 11);
    assert!(
        save.attempts
            .iter()
            .all(|attempt| matches!(attempt.outcome, SaveOutcome::Succeeded))
    );
    Ok(())
}
