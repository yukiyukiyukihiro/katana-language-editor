use super::super::{check_dispatch, fixed_oracle};
use super::{FixedFixture, TestResult, settings};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{TextTabGroup, TextTabGroups};
use serde_json::json;
use std::{fs, path::PathBuf};

impl FixedFixture {
    pub fn check_rich_snapshot() -> TestResult {
        let mut f = Self::new()?;
        let [pinned, selected] = f.seed_rich()?;
        let first = f.path("raw/./missing-first.md");
        let second = f.path("raw/./missing-second.md");
        let mut members = Vec::new();
        let mut expanded = vec!["a/custom".into(), "z/custom".into()];
        for member in [first, second] {
            check_dispatch(f.create(0, member.clone()))?;
            members.push(member.clone());
            f.assert_session(fixed_oracle::rich(&pinned, &selected, &members, &expanded))?;
            f.assert_rich_caller(&pinned, &selected)?;
            f.assert_retained(&pinned, &selected)?;
            expanded.extend(fixed_oracle::ancestors(&member));
            expanded.sort();
            expanded.dedup();
        }
        f.close()
    }

    fn seed_rich(&mut self) -> Result<[PathBuf; 2], Box<dyn std::error::Error>> {
        let pinned = self.path("retained/./pinned.md");
        let selected = self.path("retained/selected.md");
        fs::create_dir_all(self.path("retained"))?;
        fs::write(&pinned, b"pinned bytes")?;
        fs::write(&selected, b"selected bytes")?;
        Records::push(&mut self.nav.registry, &pinned, true, Payload::Unloaded);
        Records::push(&mut self.nav.registry, &selected, false, Payload::Unloaded);
        Records::active(&mut self.nav.registry, Some(1));
        self.workspace.expanded_directories = ["a/custom".into(), "z/custom".into()].into();
        self.groups = retained_groups(&pinned);
        Ok([pinned, selected])
    }

    fn assert_rich_caller(
        &self,
        pinned: &std::path::Path,
        selected: &std::path::Path,
    ) -> TestResult {
        let mut expected = settings();
        expected["workspace"] = json!({"open_tabs":[pinned.to_string_lossy(), selected.to_string_lossy()],
            "active_tab_idx":1});
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(self.path("settings.json"))?)?,
            expected
        );
        assert_eq!(self.documents.settings(), expected);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(self.path("workspace.json"))?)?,
            super::global()
        );
        assert_eq!(self.documents.global(), super::global());
        assert_eq!(self.error, None);
        assert!(self.nav.pending_document_opens().next().is_none());
        Ok(())
    }

    fn assert_retained(&self, pinned: &std::path::Path, selected: &std::path::Path) -> TestResult {
        let layout = Records::capture(&self.nav.registry);
        assert_eq!(layout.active, Some(1));
        assert_eq!(layout.slots.len(), 2);
        assert_eq!(layout.slots[0].path.as_os_str(), pinned.as_os_str());
        assert_eq!(layout.slots[1].path.as_os_str(), selected.as_os_str());
        assert!(layout.slots[0].pinned);
        assert!(!layout.slots[1].pinned);
        assert!(matches!(layout.slots[0].payload, Payload::Unloaded));
        assert!(matches!(layout.slots[1].payload, Payload::Unloaded));
        assert_eq!(fs::read(pinned)?, b"pinned bytes");
        assert_eq!(fs::read(selected)?, b"selected bytes");
        Ok(())
    }
}

fn retained_groups(pinned: &std::path::Path) -> TextTabGroups {
    TextTabGroups::new(vec![
        TextTabGroup {
            id: "keep".into(),
            name: " retained raw ".into(),
            color_hex: "#unparsed".into(),
            collapsed: true,
            members: vec![pinned.to_string_lossy().into_owned(), "unchanged".into()],
        },
        TextTabGroup {
            id: "demo".into(),
            name: "demo raw".into(),
            color_hex: "".into(),
            collapsed: false,
            members: vec!["Katana://keep".into()],
        },
    ])
}
