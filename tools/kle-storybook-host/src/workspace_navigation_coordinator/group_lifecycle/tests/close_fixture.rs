use super::support::{Fixture, TestResult, group};
use crate::TextTabGroups;
use std::path::PathBuf;

pub(super) fn recent(f: &Fixture) -> Vec<(PathBuf, bool)> {
    f.nav
        .registry
        .recently_closed()
        .map(|(p, pin)| (p.to_owned(), pin))
        .collect()
}

pub(super) fn seed_recent(f: &mut Fixture) -> TestResult {
    for name in ["q0", "q1", "q2", "q3", "q4", "q5", "q6", "q7", "q8"] {
        f.open(&[name])?;
        if name == "q4" {
            assert_eq!(f.nav.registry.toggle_pin(0), Some(true));
        }
        assert_eq!(f.nav.registry.force_close(0), Some(f.path(name)));
    }
    assert_eq!(
        recent(f),
        vec![
            (f.path("q0"), false),
            (f.path("q1"), false),
            (f.path("q2"), false),
            (f.path("q3"), false),
            (f.path("q4"), true),
            (f.path("q5"), false),
            (f.path("q6"), false),
            (f.path("q7"), false),
            (f.path("q8"), false),
        ]
    );
    Ok(())
}

pub(super) fn prepare_l7(f: &mut Fixture) -> TestResult {
    seed_recent(f)?;
    f.open(&["A", "B", "C", "D"])?;
    for index in [0, 1, 2] {
        assert_eq!(f.nav.registry.toggle_pin(index), Some(true));
    }
    let mut empty_groups = TextTabGroups::new(vec![]);
    assert!(
        empty_groups
            .prepare_add("missing", vec![f.path("B")], &mut f.nav.registry)
            .is_empty()
    );
    let expected = super::expected::Expected::new(
        f,
        &[("A", true), ("B", false), ("C", true), ("D", false)],
        Some(3),
        vec![group("g", &[]), group("g", &[])],
    );
    expected.assert_memory(f);
    super::host_setup::prepare_a(f)?;
    f.select("D")?;
    f.groups = TextTabGroups::new(vec![
        group("g", &f.members(&["A", "C", "D"])),
        group("h", &f.members(&["A", "ghost"])),
        group("oldempty", &[]),
    ]);
    Ok(())
}

pub(super) fn after_l7(f: &Fixture) -> Vec<(PathBuf, bool)> {
    vec![
        (f.path("q2"), false),
        (f.path("q3"), false),
        (f.path("q4"), true),
        (f.path("q5"), false),
        (f.path("q6"), false),
        (f.path("q7"), false),
        (f.path("q8"), false),
        (f.path("A"), true),
        (f.path("C"), true),
        (f.path("D"), false),
    ]
}

pub(super) fn before_l7(f: &Fixture) -> Vec<(PathBuf, bool)> {
    vec![
        (f.path("q0"), false),
        (f.path("q1"), false),
        (f.path("q2"), false),
        (f.path("q3"), false),
        (f.path("q4"), true),
        (f.path("q5"), false),
        (f.path("q6"), false),
        (f.path("q7"), false),
        (f.path("q8"), false),
    ]
}
