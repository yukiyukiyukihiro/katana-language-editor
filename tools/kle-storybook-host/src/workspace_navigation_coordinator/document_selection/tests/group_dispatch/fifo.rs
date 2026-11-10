use super::{
    BFixture, DocumentSelectionOutcome, TestResult, disk, expected, helpers, saved, stages,
    with_fixture,
};
use crate::text_document_registry::direct_selection::fixture::{self, Records};
use std::{fs, path::PathBuf};

#[test]
fn d05_d07_old_pending_first_duplicates_one_pop_complete_json_each_tick() -> TestResult {
    with_fixture(|f| {
        let old = f.seed_active()?;
        let p = f.path("P.md");
        let q = f.path("Q.md");
        let first = f.write("A.md", b"first")?;
        f.nav.pending_document_loads.extend([p.clone(), q.clone()]);
        let b = f.path("B.md");
        let c = f.path("C.md");
        let add = f.c_add(
            "unknown",
            vec![first.clone(), b.clone(), b.clone(), c.clone()],
            false,
        );
        stages::success(&add.save_before_open?);
        stages::success(&saved(add.first.ok_or("first")?)?);
        assert_eq!(
            helpers::pending(f),
            vec![p.clone(), q.clone(), b.clone(), b.clone(), c.clone()]
        );
        let mut tabs = vec![(old, false), (first.clone(), false)];
        helpers::all(f, &tabs, Some(1), &expected::ancestors(&first))?;
        consume(f, [p, q, b, c], &mut tabs, &first)?;
        let before = disk(f)?;
        assert!(!f.c_poll(true).repaint_required);
        assert_eq!(disk(f)?, before);
        Ok(())
    })
}

fn tick(
    f: &mut BFixture,
    path: PathBuf,
    appended: bool,
    remaining: usize,
    tabs: &mut Vec<(PathBuf, bool)>,
    active: &std::path::Path,
) -> TestResult {
    let before = disk(f)?;
    let report = f.c_poll(true);
    assert_eq!(report.popped, Some(path.clone()));
    assert!(report.repaint_required);
    assert_eq!(helpers::pending(f).len(), remaining);
    let selected = report.selection.ok_or("selection")?;
    check_selection(f, selected, appended, &before)?;
    if appended {
        tabs.push((path.clone(), false));
    }
    helpers::all(f, tabs, Some(1), &expected::ancestors(active))?;
    assert!(f.nav.search_modal_open());
    assert!(!path.try_exists()?);
    Ok(())
}

fn check_selection(
    f: &BFixture,
    selected: crate::DocumentSelectionReport,
    appended: bool,
    before: &[Vec<u8>],
) -> TestResult {
    if appended {
        assert!(matches!(
            selected.outcome,
            DocumentSelectionOutcome::AppendedUnloaded
        ));
        stages::success(&saved(selected)?);
    } else {
        assert!(matches!(
            selected.outcome,
            DocumentSelectionOutcome::BackgroundExisting
        ));
        assert!(selected.append_save.is_none());
        assert_eq!(disk(f)?, before);
    }
    Ok(())
}

fn consume(
    f: &mut BFixture,
    paths: [PathBuf; 4],
    tabs: &mut Vec<(PathBuf, bool)>,
    first: &std::path::Path,
) -> TestResult {
    let [p, q, b, c] = paths;
    let ticks = [
        (p, true, 4),
        (q, true, 3),
        (b.clone(), true, 2),
        (b, false, 1),
        (c, true, 0),
    ];
    for (path, appended, remaining) in ticks {
        tick(f, path, appended, remaining, tabs, first)?;
    }
    Ok(())
}

#[test]
fn d06_missing_invalid_virtual_background_placeholder_and_legal_active_none() -> TestResult {
    with_fixture(|f| {
        let invalid = f.write("bad.md", &[255])?;
        let paths = [
            f.path("missing.md"),
            invalid.clone(),
            PathBuf::from("Katana://queued"),
        ];
        f.nav.pending_document_loads.extend(paths.clone());
        let mut tabs = Vec::new();
        for path in paths {
            let poll = f.c_poll(false);
            assert!(poll.repaint_required);
            assert_eq!(poll.popped, Some(path.clone()));
            stages::success(&saved(poll.selection.ok_or("selection")?)?);
            if !path.to_string_lossy().starts_with("Katana://") {
                tabs.push((path, false));
            }
            helpers::all(f, &tabs, None, &["x".into()])?;
            assert_eq!(f.nav.active_path(), None);
            assert!(f.nav.active_host().is_none());
            assert_unloaded(f)?;
        }
        assert_eq!(fs::read(invalid)?, [255]);
        assert!(!f.path("missing.md").try_exists()?);
        Ok(())
    })
}

fn assert_unloaded(f: &BFixture) -> TestResult {
    for slot in Records::capture(&f.nav.registry).slots {
        assert!(!slot.pinned);
        if let fixture::Payload::Text(_host) = slot.payload {
            return Err("background materialized host".into());
        }
    }
    Ok(())
}
