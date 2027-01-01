use super::{AppCase, INITIAL, TestResult, input};
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass;

impl AppCase {
    pub(super) fn select_all_text(&mut self) -> TestResult {
        self.focus_text()?;
        self.successful(select_all_input())?;
        let selected = self.active_state()?;
        assert_eq!(selected.text, INITIAL);
        assert_eq!(selected.selection.anchor, 0);
        assert_eq!(selected.selection.focus, INITIAL.len());
        assert!(!selected.dirty);
        Ok(())
    }

    pub(super) fn bold_for_save(&mut self) -> TestResult {
        self.select_all_text()?;
        let mut bold = input();
        self.artifact(input(), &mut |locator| {
            let request = locator
                .request_accesskit_activation("bold", KucInteractionActionClass::FloatingToolbar)?;
            locator.queue_request(request, &mut bold)?;
            Ok(())
        })?;
        self.successful(bold)?;
        Ok(())
    }

    pub(super) fn focus_text(&mut self) -> TestResult {
        let mut trace = None;
        self.artifact(input(), &mut |locator| {
            trace = Some(locator.begin_text_focus()?);
            Ok(())
        })?;
        while let Some(mut current) = trace.take() {
            let mut raw = input();
            current.apply_to_raw_input_once(&mut raw)?;
            let mut applied = Some(current);
            self.artifact(raw, &mut |locator| {
                trace = applied
                    .take()
                    .ok_or("focus continuation callback repeated")?
                    .advance(locator)?;
                Ok(())
            })?;
        }
        Ok(())
    }

    pub(super) fn save_from_context_menu(&mut self) -> TestResult {
        let mut open = input();
        self.artifact(input(), &mut |locator| {
            let request = locator.request_context_open()?;
            locator.queue_request(request, &mut open)?;
            Ok(())
        })?;
        let mut save = input();
        self.artifact(open, &mut |locator| {
            let request = locator
                .request_accesskit_activation("save", KucInteractionActionClass::ContextMenuItem)?;
            locator.queue_request(request, &mut save)?;
            Ok(())
        })?;
        self.successful(save)?;
        Ok(())
    }
}

pub(super) fn select_all_input() -> egui::RawInput {
    let mut raw = input();
    let modifiers = egui::Modifiers {
        ctrl: true,
        command: true,
        ..egui::Modifiers::default()
    };
    for pressed in [true, false] {
        raw.events.push(egui::Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    raw
}

pub(super) fn gutter_click(point: egui::Pos2) -> egui::RawInput {
    let mut raw = input();
    raw.events.push(egui::Event::PointerMoved(point));
    for pressed in [true, false] {
        raw.events.push(egui::Event::PointerButton {
            pos: point,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        });
    }
    raw
}
