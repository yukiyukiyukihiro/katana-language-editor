use super::{TestResult, helpers, initial_groups_plus, stages, undelivered, with_fixture};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};

#[cfg(unix)]
#[path = "paths/unix.rs"]
mod unix;

#[test]
fn i5_leading_curdir_is_distinct_and_does_not_unpin_plain_path() -> TestResult {
    with_fixture(|f| {
        let plain = std::path::Path::new("A");
        let dotted = std::path::Path::new("./A");
        assert_ne!(plain, dotted);
        Records::push(&mut f.nav.registry, plain, true, Payload::Unloaded);
        Records::push(&mut f.nav.registry, dotted, true, Payload::Unloaded);
        let before = super::capture::Slots::new(f);
        let report = f.i5_create("leading", "", vec![dotted.into()], false);
        undelivered(&report);
        stages::success(&report.dispatch.save_before_open?);
        assert!(report.dispatch.to_open.is_empty());
        assert!(report.dispatch.first.is_none());
        before.check(f, &[0, 1], &[true, false], None)?;
        let groups = serde_json::json!([
            {"id":"g","name":"first","color_hex":"#123456","collapsed":true,"members":["A","A"]},
            {"id":"demo","name":"demo","color_hex":"#123456","collapsed":true,"members":["Katana://keep"]},
            {"id":report.group_id,"name":"leading","color_hex":"","collapsed":false,"members":["./A"]}
        ]);
        helpers::with_groups(
            f,
            &[(plain.into(), true), (dotted.into(), false)],
            None,
            groups,
        )
    })
}

#[test]
fn i5_raw_dot_alias_removal_uses_strings_but_open_and_first_unpin_use_path_equality() -> TestResult
{
    with_fixture(|f| {
        let a = f.path("A.md");
        let alias = f.root.join(".").join("A.md");
        assert_eq!(a, alias);
        assert_ne!(a.as_os_str(), alias.as_os_str());
        Records::push(&mut f.nav.registry, &a, true, Payload::Unloaded);
        Records::push(&mut f.nav.registry, &alias, true, Payload::Unloaded);
        let report = f.i5_create("alias", "", vec![alias.clone(), alias.clone()], false);
        undelivered(&report);
        stages::success(&report.dispatch.save_before_open?);
        assert!(report.dispatch.to_open.is_empty());
        assert!(report.dispatch.first.is_none());
        let layout = Records::capture(&f.nav.registry);
        assert_eq!(layout.slots[0].path.as_os_str(), a.as_os_str());
        assert_eq!(layout.slots[1].path.as_os_str(), alias.as_os_str());
        assert!(!layout.slots[0].pinned && layout.slots[1].pinned);
        helpers::with_groups(
            f,
            &[(a, false), (alias.clone(), true)],
            None,
            initial_groups_plus(&report.group_id, "alias", "", &[alias.clone(), alias]),
        )
    })
}
