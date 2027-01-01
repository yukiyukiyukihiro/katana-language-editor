use super::{Case, Fixture, TestResult, checked_saved_session_bytes};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use kle_storybook_host::{SelectionIntent, WorkspaceOwnerView};

const DOCUMENTS: [(&str, &str); 4] = [
    ("document.md", ORIGINAL),
    ("second.md", SECONDARY),
    ("third.md", "third bulk-close tab\n"),
    ("fourth.md", "fourth bulk-close tab\n"),
];

pub(super) fn setup(case: &Case) -> TestResult<Fixture> {
    let mut fixture = Fixture::new()?;
    for (name, content) in DOCUMENTS.iter().copied().skip(1) {
        let path = fixture.root.join(name);
        std::fs::write(&path, content)?;
        let intent = if name == case.anchor {
            SelectionIntent::Foreground
        } else {
            SelectionIntent::Background
        };
        let operation = fixture
            .owner
            .try_borrow_mut()?
            .select_document(&path, intent)?;
        operation.binding_epoch?;
        let saved = operation
            .outcome
            .append_save
            .ok_or("background append was not saved")??;
        assert!(!saved.has_failed());
    }
    fixture.host.input_events(Vec::new())?;
    checked_saved_session_bytes(&fixture)?;
    let owner = fixture.owner.try_borrow()?;
    let names = DOCUMENTS.map(|(name, _)| name);
    assert_view(&fixture, &owner.view(), &names, case.before_active);
    drop(owner);
    Ok(fixture)
}

pub(super) fn queued(fixture: &Fixture, case: &Case) -> TestResult {
    let owner = fixture.owner.try_borrow()?;
    assert_eq!(
        owner.pending_tab_bulk_close().map(|(scope, _)| scope),
        Some(case.action)
    );
    assert_view(
        fixture,
        &owner.view(),
        &DOCUMENTS.map(|(name, _)| name),
        case.before_active,
    );
    Ok(())
}

pub(super) fn applied(fixture: &Fixture, case: &Case) -> TestResult {
    let owner = fixture.owner.try_borrow()?;
    assert!(owner.pending_tab_bulk_close().is_none());
    assert_view(fixture, &owner.view(), case.remaining, case.active);
    Ok(())
}

fn assert_view(
    fixture: &Fixture,
    view: &WorkspaceOwnerView<'_>,
    names: &[&str],
    active: Option<&str>,
) {
    let expected = names
        .iter()
        .map(|name| fixture.root.join(name))
        .collect::<Vec<_>>();
    let actual = view
        .documents
        .iter()
        .map(|document| &document.path)
        .collect::<Vec<_>>();
    assert_eq!(actual, expected.iter().collect::<Vec<_>>());
    assert_eq!(
        view.raw_active_index
            .and_then(|index| view.documents.get(index))
            .map(|document| &document.path),
        active.map(|name| fixture.root.join(name)).as_ref(),
    );
    assert!(view.pending_close_confirm.is_none());
}

pub(super) fn source_files(fixture: &Fixture) -> TestResult {
    for (name, content) in DOCUMENTS {
        assert_eq!(std::fs::read(fixture.root.join(name))?, content.as_bytes());
    }
    Ok(())
}
