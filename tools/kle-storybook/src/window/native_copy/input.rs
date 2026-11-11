use crate::host_types::{STORYBOOK_VIEWPORT_HEIGHT, STORYBOOK_VIEWPORT_WIDTH};

pub(super) fn raw(events: Vec<egui::Event>) -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                STORYBOOK_VIEWPORT_WIDTH as f32,
                STORYBOOK_VIEWPORT_HEIGHT as f32,
            ),
        )),
        events,
        ..egui::RawInput::default()
    }
}

pub(super) fn primary_a() -> Vec<egui::Event> {
    key(
        egui::Key::A,
        egui::Modifiers {
            command: true,
            mac_cmd: true,
            ..egui::Modifiers::default()
        },
    )
}

pub(super) fn end() -> Vec<egui::Event> {
    key(egui::Key::End, egui::Modifiers::default())
}

pub(super) fn shift_left() -> Vec<egui::Event> {
    key(
        egui::Key::ArrowLeft,
        egui::Modifiers {
            shift: true,
            ..egui::Modifiers::default()
        },
    )
}

fn key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    [true, false]
        .map(|pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .to_vec()
}
