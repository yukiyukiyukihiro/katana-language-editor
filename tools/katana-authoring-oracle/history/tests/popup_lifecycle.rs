use egui::{Context, Id, Popup};

#[test]
fn opening_requested_group_popup_replaces_existing_tab_menu() {
    let context = Context::default();
    let tab_menu = Id::new("tab-context-menu");
    let requested_group = Id::new("group_popup").with("g");
    Popup::open_id(&context, tab_menu);
    assert!(Popup::is_id_open(&context, tab_menu));
    assert!(!Popup::is_id_open(&context, requested_group));
    Popup::open_id(&context, requested_group);
    assert!(!Popup::is_id_open(&context, tab_menu));
    assert!(Popup::is_id_open(&context, requested_group));
    Popup::close_id(&context, requested_group);
    assert!(!Popup::is_any_open(&context));
}

#[test]
fn repeated_request_keeps_only_the_same_group_popup_open() {
    let context = Context::default();
    let first_group = Id::new("group_popup").with("g");
    let second_group = Id::new("group_popup").with("other");
    for _ in 0..2 {
        Popup::open_id(&context, first_group);
        assert!(Popup::is_id_open(&context, first_group));
        assert!(!Popup::is_id_open(&context, second_group));
    }
    Popup::open_id(&context, second_group);
    assert!(!Popup::is_id_open(&context, first_group));
    assert!(Popup::is_id_open(&context, second_group));
}
