use super::super::GroupLifecycleAction;
use super::close_fixture;
use super::expected::Expected;
use super::support::{Fixture, group};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Rename,
    Recolor,
    Ungroup,
    Remove,
    Collapse,
    Close,
}

pub const CASES: [Case; 6] = [
    Case::Rename,
    Case::Recolor,
    Case::Ungroup,
    Case::Remove,
    Case::Collapse,
    Case::Close,
];

impl Case {
    pub fn action(self, f: &Fixture) -> GroupLifecycleAction {
        match self {
            Self::Rename => GroupLifecycleAction::Rename {
                id: "g".into(),
                name: " ".into(),
            },
            Self::Recolor => GroupLifecycleAction::Recolor {
                id: "g".into(),
                color_hex: "raw".into(),
            },
            Self::Ungroup => GroupLifecycleAction::Ungroup { id: "g".into() },
            Self::Remove => GroupLifecycleAction::RemoveMember { path: f.path("A") },
            Self::Collapse => GroupLifecycleAction::ToggleCollapse { id: "g".into() },
            Self::Close => GroupLifecycleAction::Close { id: "g".into() },
        }
    }

    pub fn expected(self, f: &Fixture) -> Expected {
        let groups = self.groups(f);
        let tabs = if self == Self::Close {
            vec![("B", false)]
        } else {
            vec![("A", true), ("B", false), ("C", true), ("D", false)]
        };
        let active = match self {
            Self::Close => 0,
            Self::Collapse => 1,
            Self::Rename | Self::Recolor | Self::Ungroup | Self::Remove => 3,
        };
        Expected::new(f, &tabs, Some(active), groups)
    }

    fn groups(self, f: &Fixture) -> Vec<crate::TextTabGroup> {
        let mut g = group("g", &f.members(&["A", "C", "D"]));
        let h = group("h", &f.members(&["A", "ghost"]));
        let empty = group("oldempty", &[]);
        match self {
            Self::Rename => {
                g.name = " ".into();
                vec![g, h, empty]
            }
            Self::Recolor => {
                g.color_hex = "raw".into();
                vec![g, h, empty]
            }
            Self::Ungroup | Self::Close => vec![h, empty],
            Self::Remove => vec![
                group("g", &f.members(&["C", "D"])),
                group("h", &f.members(&["ghost"])),
            ],
            Self::Collapse => {
                g.collapsed = true;
                vec![g, h, empty]
            }
        }
    }

    pub fn assert_recent(self, f: &Fixture) {
        let expected = if self == Self::Close {
            close_fixture::after_l7(f)
        } else {
            close_fixture::before_l7(f)
        };
        assert_eq!(close_fixture::recent(f), expected);
    }
}
