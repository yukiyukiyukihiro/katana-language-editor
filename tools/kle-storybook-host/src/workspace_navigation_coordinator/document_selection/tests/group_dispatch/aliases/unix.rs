use super::super::{TestResult, expected, helpers, saved, stages, with_fixture};
use crate::text_document_registry::direct_selection::fixture::{self, Records};
#[cfg(not(target_os = "macos"))]
use std::{ffi::OsString, os::unix::ffi::OsStringExt};
use std::{fs, os::unix::fs::symlink};

#[cfg(target_os = "macos")]
mod macos;

#[test]
fn d08_symlink_raw_identity_is_separate_even_same_canonical_file() -> TestResult {
    with_fixture(|f| {
        let plain = f.write("A.md", b"source")?;
        let link = f.path("link.md");
        symlink(&plain, &link)?;
        let add = f.c_add("unknown", vec![plain.clone(), link.clone()], false);
        stages::success(&add.save_before_open?);
        stages::success(&saved(add.first.ok_or("first")?)?);
        stages::success(&saved(f.c_poll(false).selection.ok_or("link poll")?)?);
        assert_eq!(fs::canonicalize(&plain)?, fs::canonicalize(&link)?);
        assert_eq!(f.nav.open_count(), 2);
        let actual = Records::capture(&f.nav.registry);
        assert_eq!(actual.slots[1].path.as_os_str(), link.as_os_str());
        helpers::all(
            f,
            &[(plain.clone(), false), (link, false)],
            Some(0),
            &expected::ancestors(&plain),
        )
    })
}

#[cfg(not(target_os = "macos"))]
#[test]
fn d08_non_utf8_raw_distinct_paths_not_lossy_deduplicated() -> TestResult {
    with_fixture(|f| {
        let one = f.root.join(OsString::from_vec(b"raw\xff.md".to_vec()));
        let two = f.root.join(OsString::from_vec(b"raw\xfe.md".to_vec()));
        fs::write(&one, b"one")?;
        fs::write(&two, b"two")?;
        assert_ne!(one.as_os_str(), two.as_os_str());
        assert_eq!(one.to_string_lossy(), two.to_string_lossy());
        let add = f.c_add("unknown", vec![one.clone(), two.clone()], false);
        stages::success(&add.save_before_open?);
        stages::success(&saved(add.first.ok_or("first")?)?);
        stages::success(&saved(f.c_poll(false).selection.ok_or("two poll")?)?);
        let actual = Records::capture(&f.nav.registry);
        assert_eq!(actual.slots.len(), 2);
        assert_eq!(actual.slots[0].path.as_os_str(), one.as_os_str());
        assert_eq!(actual.slots[1].path.as_os_str(), two.as_os_str());
        helpers::all(
            f,
            &[(one.clone(), false), (two.clone(), false)],
            Some(0),
            &expected::ancestors(&one),
        )?;
        assert_eq!(fs::read(one)?, b"one");
        assert_eq!(fs::read(two)?, b"two");
        Ok(())
    })
}

#[cfg(not(target_os = "macos"))]
#[test]
fn d08_lossy_group_members_all_removed_but_raw_unpin_and_open_use_distinct_paths() -> TestResult {
    with_fixture(|f| {
        let one = f.root.join(OsString::from_vec(b"raw\xff.md".to_vec()));
        let two = f.root.join(OsString::from_vec(b"raw\xfe.md".to_vec()));
        fs::write(&one, b"one")?;
        fs::write(&two, b"two")?;
        seed_lossy(f, &one, &two);
        let add = f.c_add("unknown", vec![one.clone(), two.clone()], false);
        stages::success(&add.save_before_open?);
        stages::success(&saved(add.first.ok_or("second raw path not opened")?)?);
        assert_eq!(add.to_open, vec![two.clone()]);
        let current = Records::capture(&f.nav.registry);
        assert_eq!(current.slots.len(), 2);
        assert!(!current.slots[0].pinned);
        assert_eq!(current.slots[0].path.as_os_str(), one.as_os_str());
        assert_eq!(current.slots[1].path.as_os_str(), two.as_os_str());
        assert!(matches!(
            &current.slots[0].payload,
            fixture::Payload::Unloaded
        ));
        assert_eq!(f.nav.active_host().ok_or("two host")?.state().text, "two");
        lossy_json(f, &one, &two)?;
        assert_eq!(fs::read(one)?, b"one");
        assert_eq!(fs::read(two)?, b"two");
        Ok(())
    })
}

#[cfg(not(target_os = "macos"))]
fn lossy_json(
    f: &super::super::BFixture,
    one: &std::path::Path,
    two: &std::path::Path,
) -> TestResult {
    let groups = serde_json::json!([{"id":"other","name":"other","color_hex":"#123456","collapsed":true,"members":[]}]);
    helpers::with_groups_expanded(
        f,
        &[(one.to_owned(), false), (two.to_owned(), false)],
        Some(1),
        groups,
        &expected::ancestors(two),
    )
}

fn seed_lossy(f: &mut super::super::BFixture, one: &std::path::Path, two: &std::path::Path) {
    assert_eq!(one.to_string_lossy(), two.to_string_lossy());
    f.groups = crate::TextTabGroups::new(vec![crate::TextTabGroup {
        id: "other".into(),
        name: "other".into(),
        color_hex: "#123456".into(),
        collapsed: true,
        members: vec![
            one.to_string_lossy().into_owned(),
            two.to_string_lossy().into_owned(),
        ],
    }]);
    Records::push(&mut f.nav.registry, one, true, fixture::Payload::Unloaded);
}
