use super::{TestResult, fixture::Fixture};
use crate::ActiveDocumentView;
use std::rc::Rc;

#[test]
fn four_active_kinds_read_without_loading_or_normalizing() -> TestResult {
    for raw in [None, Some(0), Some(1), Some(91)] {
        let fixture = Fixture::new(raw, true)?;
        let bytes = fixture.disk()?;
        let view = fixture.owner.view();
        assert_eq!(view.raw_active_index, raw);
        assert_eq!(view.binding_epoch?, 0);
        match raw {
            None => assert_eq!(view.active, ActiveDocumentView::None),
            Some(0) => assert!(matches!(view.active, ActiveDocumentView::Text { .. })),
            Some(1) => assert_eq!(
                view.active,
                ActiveDocumentView::Unloaded {
                    path: fixture.paths[1].clone()
                }
            ),
            Some(91) => assert_eq!(
                view.active,
                ActiveDocumentView::InvalidRaw { index: 91, len: 3 }
            ),
            _ => unreachable!(),
        }
        let stamp = fixture.owner.binding_stamp()?;
        assert_eq!(fixture.owner.accepts_binding(&stamp)?, raw == Some(0));
        assert_eq!(fixture.disk()?, bytes);
        fixture.unchanged_hosts()?;
    }
    Ok(())
}

#[test]
fn raw91_group_save_and_empty_restore_keep_raw_and_every_host() -> TestResult {
    let mut fixture = Fixture::new(Some(91), true)?;
    let added = fixture.owner.add_group_and_open("unknown", Vec::new())?;
    assert_eq!(added.binding_epoch?, 0);
    added.outcome.save_before_open?;
    assert_eq!(fixture.saved()?["workspace"]["active_tab_idx"], 91);
    let bytes = fixture.disk()?;
    assert!(fixture.owner.restore_closed_document()?.outcome.is_none());
    assert_eq!(fixture.disk()?, bytes);
    assert_eq!(fixture.owner.view().raw_active_index, Some(91));
    assert_eq!(
        fixture.saved()?["keep"]["opaque"],
        serde_json::json!([7, "x"])
    );
    fixture.unchanged_hosts()
}

#[test]
fn stamp_is_not_an_owner_or_host_retention_or_cross_domain_authority() -> TestResult {
    let fixture = Fixture::new(Some(0), false)?;
    let host = fixture
        .owner
        .coordinator
        .active_host()
        .ok_or("active host")?
        .clone();
    let state_count = Rc::strong_count(&host.shared());
    let error_count = Rc::strong_count(&host.effect_error_slot());
    let stamp = fixture.owner.binding_stamp()?;
    assert_eq!(Rc::strong_count(&host.shared()), state_count);
    assert_eq!(Rc::strong_count(&host.effect_error_slot()), error_count);
    let other = Fixture::new(Some(0), false)?;
    assert!(!other.owner.accepts_binding(&stamp)?);
    fixture.unchanged_hosts()?;
    other.unchanged_hosts()?;
    drop(fixture);
    assert_eq!(Rc::strong_count(&host.shared()), 2);
    Ok(())
}
