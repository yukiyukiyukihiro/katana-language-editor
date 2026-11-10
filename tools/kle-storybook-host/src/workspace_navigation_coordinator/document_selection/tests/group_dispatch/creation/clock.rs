use super::{TestResult, helpers, initial_groups_plus, stages, undelivered, with_fixture};
use chrono::Utc;

fn assert_clock_id(id: &str, before: i64, after: i64) -> TestResult {
    let timestamp = id.strip_prefix("group_").ok_or("prefix")?.parse::<i64>()?;
    assert!(before <= timestamp && timestamp <= after);
    Ok(())
}

#[test]
fn i5_public_clock_between_real_utc_bounds_empty_group_save_and_pending_preserved() -> TestResult {
    with_fixture(|f| {
        let pending = f.path("old-pending.md");
        f.nav.pending_document_loads.push_back(pending.clone());
        let before = Utc::now().timestamp_micros();
        let report = f.i5_create("", "", vec![], true);
        let after = Utc::now().timestamp_micros();
        assert_clock_id(&report.group_id, before, after)?;
        undelivered(&report);
        assert_eq!(helpers::pending(f), [pending]);
        assert!(report.dispatch.to_open.is_empty());
        assert!(report.dispatch.enqueued.is_empty());
        assert!(report.dispatch.first.is_none());
        stages::success(&report.dispatch.save_before_open?);
        assert!(f.nav.active_host().is_none());
        assert!(f.nav.active_path().is_none());
        helpers::with_groups(
            f,
            &[],
            None,
            initial_groups_plus(&report.group_id, "", "", &[]),
        )?;
        assert_eq!(f.error, None);
        Ok(())
    })
}
