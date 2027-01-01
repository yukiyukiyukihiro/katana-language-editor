use super::{TestResult, filesystem, fixture::with_fixture, model, runner};
use crate::{TextReorderError, TextTabGroups};
use std::fs;

#[test]
fn j5_invalid_same_has_no_event_no_cleanup_no_save() -> TestResult {
    for (length, index) in [(3, 3), (3, usize::MAX), (0, 0)] {
        with_fixture(|f| {
            if length == 3 {
                f.b0()?;
            } else {
                f.groups = TextTabGroups::new(vec![
                    model::group(f, "g", &["X"]),
                    model::group(f, "e", &[]),
                ]);
                fs::remove_file(f.destinations()[1].clone())?;
            }
            let registry = f.nav.registry.persistent_snapshot();
            let groups = f.groups.clone();
            let documents = f.documents.clone();
            let error = f.error.clone();
            let disk = filesystem::observe(&f.destinations())?;
            let result = runner::invoke(f, index, index, Some(Some("h".into())), 0)?;
            assert!(matches!(result, Err(TextReorderError::InvalidSamePosition {
                from, to, len }) if from == index && to == index && len == length));
            assert_eq!(f.nav.registry.persistent_snapshot(), registry);
            assert_eq!(f.groups, groups);
            assert_eq!(f.documents, documents);
            assert_eq!(f.error, error);
            assert_eq!(filesystem::observe(&f.destinations())?, disk);
            Ok(())
        })?;
    }
    Ok(())
}
