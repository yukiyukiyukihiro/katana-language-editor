use crate::functional_run::FunctionalRunState;

impl FunctionalRunState {
    pub(crate) fn key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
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

    pub(crate) fn select_all() -> Vec<egui::Event> {
        Self::key(
            egui::Key::A,
            egui::Modifiers {
                command: true,
                mac_cmd: cfg!(target_os = "macos"),
                ctrl: !cfg!(target_os = "macos"),
                ..egui::Modifiers::default()
            },
        )
    }

    pub(crate) fn tab() -> Vec<egui::Event> {
        Self::key(egui::Key::Tab, egui::Modifiers::default())
    }
}
