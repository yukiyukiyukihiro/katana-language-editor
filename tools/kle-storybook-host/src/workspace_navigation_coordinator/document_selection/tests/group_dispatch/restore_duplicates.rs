use super::{
    DocumentSelectionOutcome, HostCapture, TestResult, expected, helpers, stages, with_fixture,
};
use crate::FunctionalEditorHost;
use crate::text_document_registry::direct_selection::fixture::{self, Payload, Records};
use std::fs;

#[test]
fn direct_restore_first_pin_only_stable_sort_reresolves_active_to_first_equal_path() -> TestResult {
    for pin in [false, true] {
        with_fixture(|f| {
            let path = f.write("same.md", b"same")?;
            let alias = f.root.join(".").join("same.md");
            let first = FunctionalEditorHost::with_file(&path, true)?;
            let second = FunctionalEditorHost::with_file(&alias, false)?;
            let one = HostCapture::new(&first);
            let two = HostCapture::new(&second);
            Records::push(&mut f.nav.registry, &path, !pin, Payload::Text(first));
            Records::push(&mut f.nav.registry, &alias, true, Payload::Text(second));
            Records::active(&mut f.nav.registry, Some(1));
            Records::recent(&mut f.nav.registry, &alias, pin);
            let report = f.c_restore(false).ok_or("restore")?;
            assert!(matches!(
                report.selection.outcome,
                DocumentSelectionOutcome::ReusedText
            ));
            assert!(report.selection.append_save.is_none());
            stages::success(&report.final_save?);
            assert_pair(f, &path, &alias, pin, &one, &two)?;
            assert_eq!(fs::read(&path)?, b"same");
            Ok(())
        })?;
    }
    Ok(())
}

fn assert_pair(
    f: &super::BFixture,
    path: &std::path::Path,
    alias: &std::path::Path,
    pin: bool,
    one: &HostCapture,
    two: &HostCapture,
) -> TestResult {
    let layout = Records::capture(&f.nav.registry);
    assert_eq!(layout.slots.len(), 2);
    assert_eq!(layout.active, Some(0));
    let (first, second) = if pin { (one, two) } else { (two, one) };
    let Payload::Text(a) = &layout.slots[0].payload else {
        return Err("first host".into());
    };
    let Payload::Text(b) = &layout.slots[1].payload else {
        return Err("second host".into());
    };
    first.unchanged(a)?;
    second.unchanged(b)?;
    let tabs = if pin {
        vec![(path.to_owned(), true), (alias.to_owned(), true)]
    } else {
        vec![(alias.to_owned(), true), (path.to_owned(), false)]
    };
    pair_layout(&layout, &tabs);
    helpers::all(f, &tabs, Some(0), &expected::ancestors(alias))
}

fn pair_layout(layout: &fixture::Layout, tabs: &[(std::path::PathBuf, bool)]) {
    assert_eq!(layout.slots.len(), tabs.len());
    for (i, (raw, pinned)) in tabs.iter().enumerate() {
        assert_eq!(layout.slots[i].path.as_os_str(), raw.as_os_str());
        assert_eq!(layout.slots[i].pinned, *pinned);
    }
}
