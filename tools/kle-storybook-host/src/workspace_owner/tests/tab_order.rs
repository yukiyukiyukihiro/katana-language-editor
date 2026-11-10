use super::{TestResult, fixture::Fixture};
use crate::workspace_owner::WorkspaceTabEntry as Entry;

fn expected_owner_order() -> [Entry; 4] {
    [
        Entry::GroupHeader { group_index: 0 },
        Entry::Document {
            document_index: 0,
            group_index: Some(0),
        },
        Entry::Document {
            document_index: 1,
            group_index: None,
        },
        Entry::Document {
            document_index: 2,
            group_index: None,
        },
    ]
}

#[test]
fn owner_view_preserves_order_and_active_state_without_mutation() -> TestResult {
    for raw in [None, Some(1), Some(91), Some(0), Some(2)] {
        let fixture = Fixture::new(raw, true)?;
        let disk = fixture.disk()?;
        let expected_state = fixture
            .owner
            .coordinator
            .active_host()
            .map(crate::FunctionalEditorHost::state);
        let view = fixture.owner.view();

        assert_eq!(view.raw_active_index, raw);
        assert_eq!(view.tab_order, expected_owner_order());
        assert!(!view.documents[1].loaded);
        assert_active(
            &view.active,
            raw,
            &fixture.paths[1],
            expected_state.as_ref(),
        );
        assert_eq!(fixture.disk()?, disk);
        fixture.unchanged_hosts()?;
    }
    Ok(())
}

fn assert_active(
    active: &crate::workspace_owner::ActiveDocumentView,
    raw: Option<usize>,
    unloaded_path: &std::path::Path,
    expected_state: Option<&crate::DocumentState>,
) {
    use crate::workspace_owner::ActiveDocumentView;

    match raw {
        None => assert_eq!(*active, ActiveDocumentView::None),
        Some(1) => assert_eq!(
            *active,
            ActiveDocumentView::Unloaded {
                path: unloaded_path.to_owned(),
            }
        ),
        Some(0) => assert!(matches!(active, ActiveDocumentView::Text { path, .. }
            if path == &unloaded_path.with_file_name("a.md"))),
        Some(2) => assert!(matches!(active, ActiveDocumentView::Text { path, .. }
            if path == &unloaded_path.with_file_name("b.md"))),
        Some(index) => assert_eq!(*active, ActiveDocumentView::InvalidRaw { index, len: 3 }),
    }
    if let ActiveDocumentView::Text { state, .. } = active {
        assert_eq!(Some(state), expected_state);
    }
}
