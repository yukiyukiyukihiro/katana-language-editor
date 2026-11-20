use super::rejected_reference;
use std::io;

const QUALIFIED_REFERENCES: &[&str] = &[
    "fn rogue() { let _callback = BoundInputSession::<LeaseProvider>::show_current_unforwarded; }",
    "fn rogue() { let _callback = katana_language_editor_egui::BoundInputSession::<crate::LeaseProvider>::show_current_unforwarded; }",
    "fn rogue() { let _callback = <BoundInputSession<LeaseProvider>>::show_current_unforwarded; }",
    "fn rogue(session: &mut BoundInputSession<LeaseProvider>, ui: &mut egui::Ui) { let _frame = BoundInputSession::show_current_unforwarded(session, ui); }",
    "fn rogue(session: &mut BoundInputSession<LeaseProvider>, ui: &mut egui::Ui) { let _frame = katana_language_editor_egui::BoundInputSession::show_current_unforwarded(session, ui); }",
    "fn rogue(session: &mut BoundInputSession<LeaseProvider>, ui: &mut egui::Ui) { let _frame = <BoundInputSession<LeaseProvider>>::show_current_unforwarded(session, ui); }",
    "fn rogue() { let _callback = BoundInputSession::<LeaseProvider>::r#show_current_unforwarded; }",
];

const CALLBACK_TRANSFERS: &[&str] = &[
    "fn accept<T>(_: T) {} fn rogue() { accept(BoundInputSession::<LeaseProvider>::show_current_unforwarded); }",
    "fn accept<T>(_: T) {} fn rogue() { let callback = BoundInputSession::<LeaseProvider>::show_current_unforwarded; accept(callback); }",
    "fn rogue() { let _callback = BoundInputSession::<LeaseProvider>::show_current_unforwarded as fn(_, _) -> _; }",
    "use katana_language_editor_egui::BoundInputSession as Adapter; fn rogue() { let _callback = Adapter::<LeaseProvider>::show_current_unforwarded; }",
    "use katana_language_editor_egui::BoundInputSession as Adapter; fn rogue(session: &mut Adapter<LeaseProvider>, ui: &mut egui::Ui) { let _frame = Adapter::show_current_unforwarded(session, ui); }",
    "use katana_language_editor_egui::BoundInputSession::show_current_unforwarded as draw; fn rogue() { let _callback = draw; }",
    "fn rogue() { let _callback = unknown::BoundInputSession::<LeaseProvider>::show_current_unforwarded; }",
];

#[test]
fn strict_sealed_driver_rejects_qualified_adapter_references() -> io::Result<()> {
    for extra in QUALIFIED_REFERENCES {
        rejected_reference(extra)?;
    }
    Ok(())
}

#[test]
fn strict_sealed_driver_rejects_callback_transfers_and_aliases() -> io::Result<()> {
    for extra in CALLBACK_TRANSFERS {
        rejected_reference(extra)?;
    }
    Ok(())
}
