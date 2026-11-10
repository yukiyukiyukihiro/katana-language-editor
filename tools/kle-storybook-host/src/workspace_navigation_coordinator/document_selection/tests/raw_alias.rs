use super::super::{DocumentSelectionOutcome, SelectionIntent};
use super::{
    host_capture::HostCapture,
    snapshot::Snapshot,
    support::{Fixture, TestResult, with_fixture},
};
use crate::text_document_registry::direct_selection::fixture::{self, Payload, Records};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn direct_raw_plain_to_dot_and_dot_to_plain_success_replace_requested_spelling() -> TestResult {
    for dot_first in [false, true] {
        with_fixture(|f| alias_success(f, dot_first))?;
    }
    Ok(())
}

fn alias_success(f: &mut Fixture, dot_first: bool) -> TestResult {
    let (stored, requested) = aliases(f, dot_first);
    fs::write(&stored, b"body")?;
    f.seed_active()?;
    Records::push(&mut f.nav.registry, &stored, true, Payload::Unloaded);
    let before = Snapshot::capture(f);
    let groups = f.groups.groups().to_vec();
    let report = f.select(&requested, SelectionIntent::Foreground, false);
    assert!(matches!(
        report.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    assert!(report.append_save.is_none());
    let layout = Records::capture(&f.nav.registry);
    assert_eq!(layout.slots.len(), 2);
    assert_eq!(layout.slots[1].path.as_os_str(), requested.as_os_str());
    assert!(layout.slots[1].pinned);
    assert_eq!(layout.active, Some(1));
    assert_eq!(f.groups.groups(), groups);
    before.slots_except(f, 2, Some(1))?;
    assert_eq!(f.nav.active_host().ok_or("host")?.state().text, "body");
    before.outer(f);
    assert_eq!(fs::read(&requested)?, b"body");
    Ok(())
}

#[test]
fn direct_raw_alias_failed_load_keeps_old_spelling_and_pin_both_directions() -> TestResult {
    for dot_first in [false, true] {
        with_fixture(|f| {
            let (stored, requested) = aliases(f, dot_first);
            Records::push(&mut f.nav.registry, &stored, true, Payload::Unloaded);
            let before = Snapshot::capture(f);
            let report = f.select(&requested, SelectionIntent::Foreground, false);
            assert!(matches!(
                report.outcome,
                DocumentSelectionOutcome::RetainedUnloaded(_error)
            ));
            assert!(report.append_save.is_none());
            before.slots(f, 1)?;
            assert_eq!(
                f.nav.active_path().ok_or("path")?.as_os_str(),
                stored.as_os_str()
            );
            assert_eq!(f.nav.registry.is_pinned(0), Some(true));
            assert!(f.nav.active_host().is_none());
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn direct_loaded_raw_alias_does_not_rewrite_reload_or_reset_same_path_jump() -> TestResult {
    for dot_first in [false, true] {
        with_fixture(|f| {
            let (stored, requested) = aliases(f, dot_first);
            fs::write(&stored, b"loaded")?;
            f.nav.select_filename(&stored, true)?;
            f.nav.scroll_to_line = Some(75);
            let before = Snapshot::capture(f);
            fs::remove_file(&stored)?;
            let report = f.select(&requested, SelectionIntent::Foreground, false);
            assert!(matches!(
                report.outcome,
                DocumentSelectionOutcome::ReusedText
            ));
            assert!(report.append_save.is_none());
            before.slots(f, 1)?;
            assert_eq!(
                f.nav.active_path().ok_or("path")?.as_os_str(),
                stored.as_os_str()
            );
            assert_eq!(f.nav.scroll_to_line(), Some(75));
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn direct_first_alias_slot_changes_but_second_equal_slot_and_other_hosts_stay_unchanged()
-> TestResult {
    with_fixture(|f| {
        let (stored, requested) = aliases(f, false);
        fs::write(&stored, b"first lazy")?;
        Records::push(&mut f.nav.registry, &stored, true, Payload::Unloaded);
        let second = crate::FunctionalEditorHost::with_file(&requested, true)?;
        Records::push(
            &mut f.nav.registry,
            &requested,
            false,
            Payload::Text(second.clone()),
        );
        let host_before = HostCapture::new(&second);
        f.seed_active()?;
        let before = Records::capture(&f.nav.registry);
        let snapshot = Snapshot::capture(f);
        let report = f.select(&requested, SelectionIntent::Foreground, false);
        assert!(matches!(
            report.outcome,
            DocumentSelectionOutcome::ReusedText
        ));
        assert!(report.append_save.is_none());
        assert_first_only(f, &before, &requested)?;
        snapshot.slots_except(f, 3, Some(0))?;
        host_before.unchanged(&second)?;
        assert_eq!(f.groups.groups(), super::support::groups());
        Ok(())
    })
}

fn assert_first_only(f: &Fixture, before: &fixture::Layout, requested: &Path) -> TestResult {
    let after = Records::capture(&f.nav.registry);
    assert_eq!(after.slots.len(), before.slots.len());
    assert_eq!(after.active, Some(0));
    assert_eq!(after.slots[0].path.as_os_str(), requested.as_os_str());
    assert!(after.slots[0].pinned);
    assert!(matches!(&after.slots[0].payload, Payload::Text(_host)));
    for index in 1..before.slots.len() {
        assert_eq!(
            after.slots[index].path.as_os_str(),
            before.slots[index].path.as_os_str()
        );
        assert_eq!(after.slots[index].pinned, before.slots[index].pinned);
        let Payload::Text(host) = &before.slots[index].payload else {
            return Err("expected text fixture".into());
        };
        let Payload::Text(actual) = &after.slots[index].payload else {
            return Err("lost text fixture".into());
        };
        HostCapture::new(host).unchanged(actual)?;
    }
    assert_eq!(after.recent, before.recent);
    Ok(())
}

fn aliases(f: &Fixture, dot_first: bool) -> (PathBuf, PathBuf) {
    let plain = f.path("A.md");
    let dot = f.root.join(".").join("A.md");
    assert_eq!(plain, dot);
    assert_ne!(plain.as_os_str(), dot.as_os_str());
    if dot_first {
        (dot, plain)
    } else {
        (plain, dot)
    }
}
