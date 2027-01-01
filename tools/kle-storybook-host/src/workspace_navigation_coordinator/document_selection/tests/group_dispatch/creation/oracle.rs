use super::super::HostCapture;
use super::{
    BFixture, DocumentSelectionOutcome, TestResult, expected, helpers, initial_groups_plus, read,
    stages, undelivered, with_fixture,
};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use std::{fs, path::Path, slice::from_ref};

fn check_first(first: crate::DocumentSelectionReport) -> TestResult {
    assert!(matches!(
        first.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    stages::success(&first.append_save.ok_or("append save")??);
    Ok(())
}

fn check_loaded(f: &BFixture, old: &Path, settings: &Path) -> TestResult {
    let host = f.nav.active_host().ok_or("settings host")?;
    let loaded: serde_json::Value = serde_json::from_str(&host.state().text)?;
    assert_eq!(loaded, expected::settings(&[old.into()], Some(0)));
    assert!(host.state().read_only);
    assert_ne!(read(settings)?, loaded);
    Ok(())
}

fn check_original(f: &BFixture, original: &HostCapture) -> TestResult {
    let layout = Records::capture(&f.nav.registry);
    let Payload::Text(host) = &layout.slots[0].payload else {
        return Err("old payload".into());
    };
    original.unchanged(host)
}

#[test]
fn i5_settings_itself_proves_real_save0_before_foreground_then_append_full_json() -> TestResult {
    with_fixture(|f| {
        let old = f.seed_active()?;
        let original = super::super::HostCapture::new(f.nav.active_host().ok_or("old host")?);
        let settings = f.path("settings/settings.json");
        let tail = f.path("tail.md");
        let members = vec![settings.clone(), tail.clone()];
        let report = f.i5_create("created", "#123", members.clone(), true);
        undelivered(&report);
        assert_eq!(report.dispatch.to_open, members);
        assert_eq!(report.dispatch.enqueued.as_slice(), from_ref(&tail));
        stages::success(&report.dispatch.save_before_open?);
        check_first(report.dispatch.first.ok_or("first")?)?;
        check_loaded(f, &old, &settings)?;
        check_original(f, &original)?;
        helpers::with_groups_expanded(
            f,
            &[(old.clone(), false), (settings.clone(), false)],
            Some(1),
            initial_groups_plus(&report.group_id, "created", "#123", &members),
            &expected::ancestors(&settings),
        )?;
        assert_eq!(fs::read(old)?, b"alpha");
        assert_eq!(helpers::pending(f), [tail]);
        assert!(f.nav.search_modal_open());
        Ok(())
    })
}
