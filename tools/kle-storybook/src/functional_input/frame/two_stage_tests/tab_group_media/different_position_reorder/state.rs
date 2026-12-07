use super::{DOCUMENT, Fixture, LEFT, RIGHT, SOURCE, TestResult, checked_saved_session_bytes};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use kle_storybook_host::{ActiveDocumentView, SelectionIntent};
use std::path::{Path, PathBuf};

const GROUP: &str = "Source group";

pub(super) fn setup() -> TestResult<Fixture> {
    let mut fixture = Fixture::new()?;
    std::fs::write(fixture.root.join(LEFT), b"third position target\n")?;
    std::fs::write(fixture.root.join(RIGHT), b"fourth position target\n")?;
    let creation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        GROUP.into(),
        super::super::FIXTURE_COLOR.into(),
        vec![fixture.root.join(SOURCE)],
    )?;
    creation.binding_epoch?;
    creation.outcome.dispatch.save_before_open?;
    for name in [LEFT, RIGHT] {
        let opened = fixture
            .owner
            .try_borrow_mut()?
            .select_document(&fixture.root.join(name), SelectionIntent::Background)?;
        opened.binding_epoch?;
        opened
            .outcome
            .append_save
            .ok_or("background document append was not saved")??;
    }
    fixture.host.input_events(Vec::new())?;
    assert_old_state(&fixture, &checked_saved_session_bytes(&fixture)?)?;
    Ok(fixture)
}

pub(super) fn assert_old_state(fixture: &Fixture, initial_bytes: &[u8]) -> TestResult {
    assert_eq!(checked_saved_session_bytes(fixture)?, initial_bytes);
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    assert_eq!(
        paths(&view.documents),
        expected_paths(fixture, [DOCUMENT, SOURCE, LEFT, RIGHT])
    );
    assert_eq!(view.raw_active_index, Some(1));
    assert_eq!(view.groups.groups().len(), 1);
    assert_eq!(
        view.groups.groups()[0].members,
        [fixture.root.join(SOURCE).display().to_string()]
    );
    assert_active_document(&view.active, &fixture.root.join(SOURCE))?;
    assert_files(fixture)
}

pub(super) fn assert_new_state(fixture: &Fixture, initial_bytes: &[u8]) -> TestResult<Vec<u8>> {
    let after = checked_saved_session_bytes(fixture)?;
    assert_ne!(after, initial_bytes);
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    assert_eq!(
        paths(&view.documents),
        expected_paths(fixture, [DOCUMENT, LEFT, SOURCE, RIGHT])
    );
    assert_eq!(view.raw_active_index, Some(2));
    assert!(view.groups.groups().is_empty());
    assert_active_document(&view.active, &fixture.root.join(SOURCE))?;
    assert_files(fixture)?;
    Ok(after)
}

fn assert_active_document(active: &ActiveDocumentView, expected: &Path) -> TestResult {
    let ActiveDocumentView::Text { path, state } = active else {
        return Err("expected active text document".into());
    };
    assert_eq!(path, expected);
    assert_eq!(state.text, SECONDARY);
    Ok(())
}

fn assert_files(fixture: &Fixture) -> TestResult {
    assert_eq!(
        std::fs::read(fixture.root.join(DOCUMENT))?,
        ORIGINAL.as_bytes()
    );
    assert_eq!(
        std::fs::read(fixture.root.join(SOURCE))?,
        SECONDARY.as_bytes()
    );
    assert_eq!(
        std::fs::read(fixture.root.join(LEFT))?,
        b"third position target\n"
    );
    assert_eq!(
        std::fs::read(fixture.root.join(RIGHT))?,
        b"fourth position target\n"
    );
    Ok(())
}

fn paths(documents: &[kle_storybook_host::WorkspaceDocumentView]) -> Vec<PathBuf> {
    documents
        .iter()
        .map(|document| document.path.clone())
        .collect()
}

fn expected_paths<const N: usize>(fixture: &Fixture, names: [&str; N]) -> Vec<PathBuf> {
    names
        .into_iter()
        .map(|name| fixture.root.join(name))
        .collect()
}
