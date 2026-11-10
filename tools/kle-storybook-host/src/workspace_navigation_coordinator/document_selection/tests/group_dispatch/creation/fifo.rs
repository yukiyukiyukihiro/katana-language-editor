use super::{
    BFixture, DocumentSelectionOutcome, TestResult, expected, helpers, initial_groups_plus, saved,
    stages, undelivered, with_fixture,
};
use std::path::PathBuf;

#[test]
fn i5_create_and_add_share_old_pending_first_fifo_duplicates_and_one_poll_one_item() -> TestResult {
    with_fixture(|f| {
        let old = f.seed_active()?;
        let [p, q] = seed_old_pending(f);
        let a = f.write("first.md", b"first")?;
        let b = f.path("B.md");
        let c = f.path("C.md");
        let members = vec![a.clone(), b.clone(), b.clone()];
        let report = f.i5_create("fifo", "", members.clone(), false);
        undelivered(&report);
        stages::success(&report.dispatch.save_before_open?);
        stages::success(&saved(report.dispatch.first.ok_or("first")?)?);
        assert_eq!(report.dispatch.enqueued, [b.clone(), b.clone()]);
        append_c(f, &c)?;
        assert_eq!(
            helpers::pending(f),
            [p.clone(), q.clone(), b.clone(), b.clone(), c.clone()]
        );
        consume(
            f,
            [p, q, b, c],
            vec![(old, false), (a.clone(), false)],
            &a,
            &report.group_id,
            &members,
        )?;
        check_empty(f)?;
        Ok(())
    })
}

fn seed_old_pending(f: &mut BFixture) -> [PathBuf; 2] {
    let p = f.path("old-P.md");
    let q = f.path("old-Q.md");
    f.nav.pending_document_loads.extend([p.clone(), q.clone()]);
    [p, q]
}

fn append_c(f: &mut BFixture, tail: &std::path::Path) -> TestResult {
    // 同じCキューへ後続addも投入し、共有helperの接続を確認する。
    let add = f.c_add(
        "unknown",
        vec![f.path("missing-first.md"), tail.into()],
        true,
    );
    stages::success(&add.save_before_open?);
    assert!(matches!(
        add.first.ok_or("add first")?.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(_error)
    ));
    Ok(())
}

fn consume(
    f: &mut BFixture,
    paths: [PathBuf; 4],
    mut tabs: Vec<(PathBuf, bool)>,
    active: &std::path::Path,
    id: &str,
    members: &[PathBuf],
) -> TestResult {
    let [p, q, b, c] = paths;
    for (path, appended, remaining) in [
        (p, true, 4),
        (q, true, 3),
        (b.clone(), true, 2),
        (b, false, 1),
        (c, true, 0),
    ] {
        tick(f, path, appended, remaining, &mut tabs)?;
        helpers::with_groups_expanded(
            f,
            &tabs,
            Some(1),
            initial_groups_plus(id, "fifo", "", members),
            &expected::ancestors(active),
        )?;
    }
    Ok(())
}

fn check_empty(f: &mut BFixture) -> TestResult {
    let disk = helpers::disk(f)?;
    let empty = f.c_poll(true);
    assert!(empty.popped.is_none() && empty.selection.is_none());
    assert!(!empty.repaint_required);
    assert_eq!(helpers::disk(f)?, disk);
    Ok(())
}

fn tick(
    f: &mut BFixture,
    path: PathBuf,
    appended: bool,
    remaining: usize,
    tabs: &mut Vec<(PathBuf, bool)>,
) -> TestResult {
    let before = helpers::disk(f)?;
    let poll = f.c_poll(true);
    assert_eq!(poll.popped, Some(path.clone()));
    assert!(poll.repaint_required);
    let selected = poll.selection.ok_or("selection")?;
    check_tick_selection(f, selected, appended, &before, &path, tabs)?;
    assert_eq!(helpers::pending(f).len(), remaining);
    assert!(!path.try_exists()?);
    Ok(())
}

fn check_tick_selection(
    f: &BFixture,
    selected: crate::DocumentSelectionReport,
    appended: bool,
    before: &[Vec<u8>],
    path: &std::path::Path,
    tabs: &mut Vec<(PathBuf, bool)>,
) -> TestResult {
    if appended {
        assert!(matches!(
            selected.outcome,
            DocumentSelectionOutcome::AppendedUnloaded
        ));
        stages::success(&saved(selected)?);
        tabs.push((path.to_path_buf(), false));
    } else {
        assert!(matches!(
            selected.outcome,
            DocumentSelectionOutcome::BackgroundExisting
        ));
        assert!(selected.append_save.is_none());
        assert_eq!(helpers::disk(f)?, before);
    }
    Ok(())
}
