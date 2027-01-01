use super::{BFixture, TestResult, preservation};
use crate::FunctionalEditorHost;
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use std::{fs, path::PathBuf};

pub(super) struct Six {
    pub paths: Vec<PathBuf>,
    pub old_recent: PathBuf,
}

pub(super) fn seed(f: &mut BFixture, saved_pin: bool) -> TestResult<Six> {
    let paths = vec![
        f.write("pinned.md", b"pinned")?,
        f.path("missing.md"),
        f.write("invalid.md", &[255])?,
        f.write("readonly.md", b"readonly")?,
        f.write("dirty.md", b"alpha")?,
        f.write("target.md", b"disk")?,
    ];
    Records::push(&mut f.nav.registry, &paths[0], true, Payload::Unloaded);
    Records::push(&mut f.nav.registry, &paths[1], false, Payload::Unloaded);
    Records::push(&mut f.nav.registry, &paths[2], false, Payload::Unloaded);
    push_host(f, &paths[3], true)?;
    push_host(f, &paths[4], false)?;
    Records::push(
        &mut f.nav.registry,
        &paths[5],
        !saved_pin,
        Payload::Unloaded,
    );
    Records::active(&mut f.nav.registry, Some(4));
    f.nav.scroll_to_line = Some(37);
    f.nav.set_search_modal_open(true);
    let old_recent = f.path("older.md");
    Records::recent(&mut f.nav.registry, &old_recent, true);
    Records::recent(&mut f.nav.registry, &paths[5], saved_pin);
    Ok(Six { paths, old_recent })
}

fn push_host(f: &mut BFixture, path: &std::path::Path, readonly: bool) -> TestResult {
    let host = FunctionalEditorHost::with_file(path, readonly)?;
    if readonly {
        preservation::reject_readonly(&host)?;
    } else {
        preservation::prepare(&host)?;
    }
    Records::push(&mut f.nav.registry, path, false, Payload::Text(host));
    Ok(())
}

impl Six {
    pub fn recent_with_target(&self, f: &BFixture, pin: bool) {
        let actual = Records::capture(&f.nav.registry).recent;
        assert_eq!(actual.len(), 2);
        assert_eq!(actual[0].0.as_os_str(), self.old_recent.as_os_str());
        assert!(actual[0].1);
        assert_eq!(actual[1].0.as_os_str(), self.paths[5].as_os_str());
        assert_eq!(actual[1].1, pin);
    }

    pub fn bytes(&self) -> TestResult {
        assert_eq!(fs::read(&self.paths[0])?, b"pinned");
        assert!(!self.paths[1].try_exists()?);
        assert_eq!(fs::read(&self.paths[2])?, [255]);
        assert_eq!(fs::read(&self.paths[3])?, b"readonly");
        assert_eq!(fs::read(&self.paths[4])?, b"alpha");
        Ok(())
    }

    pub fn recent(&self, f: &BFixture) {
        let actual = Records::capture(&f.nav.registry).recent;
        assert_eq!(actual.len(), 1);
        assert_eq!(actual[0].0.as_os_str(), self.old_recent.as_os_str());
        assert!(actual[0].1);
    }
}
