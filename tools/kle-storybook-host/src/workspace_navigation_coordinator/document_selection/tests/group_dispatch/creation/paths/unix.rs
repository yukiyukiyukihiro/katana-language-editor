use super::super::{
    BFixture, DocumentSelectionOutcome, TestResult, helpers, initial_groups_plus, stages,
    undelivered, with_fixture,
};
use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};

fn raw_paths(paths: &[PathBuf]) -> Vec<OsString> {
    paths.iter().map(|p| p.as_os_str().to_owned()).collect()
}

fn seed_lossy_member(f: &mut BFixture, path: &std::path::Path) {
    let mut groups = f.groups.groups().to_vec();
    groups.push(crate::TextTabGroup {
        id: "lossy-old".into(),
        name: "old".into(),
        color_hex: "raw".into(),
        collapsed: true,
        members: vec![path.to_string_lossy().into_owned()],
    });
    f.groups = crate::TextTabGroups::new(groups);
}

fn poll_raw(f: &mut BFixture, paths: [PathBuf; 2]) -> TestResult {
    for path in paths {
        let poll = f.c_poll(false);
        assert_eq!(
            poll.popped.as_ref().ok_or("popped")?.as_os_str(),
            path.as_os_str()
        );
        assert!(poll.repaint_required);
        assert!(matches!(
            poll.selection.ok_or("poll")?.outcome,
            DocumentSelectionOutcome::AppendedUnloaded
        ));
    }
    Ok(())
}

fn check_raw_first(first: crate::DocumentSelectionReport, a: &std::path::Path) -> TestResult {
    super::super::super::status::missing(&first, a, false)?;
    assert!(matches!(
        first.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(_error)
    ));
    Ok(())
}

#[test]
fn i5_non_utf8_members_are_lossy_only_in_groups_and_remain_raw_in_io_and_fifo() -> TestResult {
    with_fixture(|f| {
        let a = f.root.join(OsString::from_vec(b"bad-\xff.md".to_vec()));
        let b = f.root.join(OsString::from_vec(b"bad-\xfe.md".to_vec()));
        assert_ne!(a.as_os_str(), b.as_os_str());
        assert_eq!(a.to_string_lossy(), b.to_string_lossy());
        seed_lossy_member(f, &a);
        let members = vec![a.clone(), b.clone(), a.clone()];
        let report = f.i5_create("raw", "", members.clone(), false);
        undelivered(&report);
        stages::success(&report.dispatch.save_before_open?);
        let first = report.dispatch.first.ok_or("first")?;
        check_raw_first(first, &a)?;
        assert_eq!(raw_paths(&report.dispatch.to_open), raw_paths(&members));
        assert_eq!(
            raw_paths(&helpers::pending(f)),
            raw_paths(&[b.clone(), a.clone()])
        );
        helpers::with_groups(
            f,
            &[],
            None,
            initial_groups_plus(&report.group_id, "raw", "", &members),
        )?;
        poll_raw(f, [b, a])?;
        assert!(helpers::pending(f).is_empty());
        Ok(())
    })
}
