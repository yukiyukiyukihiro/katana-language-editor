use super::{DocumentSelectionOutcome, TestResult, expected, helpers, saved, stages, with_fixture};
use crate::text_document_registry::direct_selection::fixture::{self, Records};
use std::fs;

#[test]
fn d08_path_equal_dot_duplicate_queued_raw_spelling_kept_parent_alias_separate() -> TestResult {
    with_fixture(|f| {
        let plain = f.write("A.md", b"source")?;
        let dot = f.root.join(".").join("A.md");
        fs::create_dir(f.path("sub"))?;
        let parent = f.root.join("sub").join("..").join("A.md");
        let add = f.c_add(
            "unknown",
            vec![plain.clone(), dot.clone(), parent.clone()],
            false,
        );
        stages::success(&add.save_before_open?);
        stages::success(&saved(add.first.ok_or("first")?)?);
        assert_eq!(add.to_open.len(), 3);
        assert_eq!(helpers::pending(f)[0].as_os_str(), dot.as_os_str());
        dot_noop(f, &dot)?;
        stages::success(&saved(f.c_poll(false).selection.ok_or("parent poll")?)?);
        helpers::all(
            f,
            &[(plain.clone(), false), (parent.clone(), false)],
            Some(0),
            &expected::ancestors(&plain),
        )?;
        let layout = Records::capture(&f.nav.registry);
        assert_eq!(layout.slots[1].path.as_os_str(), parent.as_os_str());
        assert_eq!(fs::read(plain)?, b"source");
        Ok(())
    })
}

fn dot_noop(f: &mut super::BFixture, dot: &std::path::Path) -> TestResult {
    let bytes = super::disk(f)?;
    let poll = f.c_poll(true);
    assert!(poll.repaint_required);
    assert_eq!(poll.popped.ok_or("popped")?.as_os_str(), dot.as_os_str());
    let report = poll.selection.ok_or("selection")?;
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::BackgroundExisting
    ));
    assert!(report.append_save.is_none());
    assert_eq!(super::disk(f)?, bytes);
    Ok(())
}

#[cfg(unix)]
mod unix;

#[test]
fn direct_restore_lazy_raw_alias_updates_only_on_success_both_spelling_directions() -> TestResult {
    for dot_first in [false, true] {
        for succeeds in [false, true] {
            with_fixture(|f| restore_alias(f, dot_first, succeeds))?;
        }
    }
    Ok(())
}

fn restore_alias(f: &mut super::BFixture, dot_first: bool, succeeds: bool) -> TestResult {
    let (stored, requested) = alias_paths(f, dot_first);
    if succeeds {
        fs::write(&stored, b"alias")?;
    }
    Records::push(
        &mut f.nav.registry,
        &stored,
        false,
        fixture::Payload::Unloaded,
    );
    Records::recent(&mut f.nav.registry, &requested, true);
    let report = f.c_restore(true).ok_or("restore")?;
    assert!(report.selection.append_save.is_none());
    stages::success(&report.final_save?);
    let expected_raw = if succeeds { &requested } else { &stored };
    alias_result(f, &report.selection, expected_raw, &requested, succeeds)?;
    helpers::all(
        f,
        &[(expected_raw.clone(), true)],
        Some(0),
        &expected::ancestors(&requested),
    )
}

fn alias_paths(f: &super::BFixture, dot_first: bool) -> (std::path::PathBuf, std::path::PathBuf) {
    let plain = f.path("alias.md");
    let dot = f.root.join(".").join("alias.md");
    if dot_first {
        (dot, plain)
    } else {
        (plain, dot)
    }
}

fn alias_result(
    f: &super::BFixture,
    report: &crate::DocumentSelectionReport,
    raw: &std::path::Path,
    requested: &std::path::Path,
    succeeds: bool,
) -> TestResult {
    let actual = Records::capture(&f.nav.registry);
    assert_eq!(actual.slots.len(), 1);
    assert_eq!(actual.slots[0].path.as_os_str(), raw.as_os_str());
    assert!(actual.slots[0].pinned);
    assert_eq!(actual.active, Some(0));
    if succeeds {
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
    } else {
        super::status::missing(report, requested, true)?;
    }
    Ok(())
}
