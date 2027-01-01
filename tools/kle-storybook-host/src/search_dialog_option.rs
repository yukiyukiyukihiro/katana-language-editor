use katana_ui_core::egui::text_command_surface::KucDialogTarget;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SearchDialogOption {
    MatchCase,
    MatchWord,
    UseRegex,
}

impl SearchDialogOption {
    pub(crate) fn target(self) -> KucDialogTarget {
        let bytes: &[u8] = match self {
            Self::MatchCase => b"match-case",
            Self::MatchWord => b"match-word",
            Self::UseRegex => b"use-regex",
        };
        KucDialogTarget::from_opaque_bytes(bytes)
    }

    pub(crate) fn from_target(target: &KucDialogTarget) -> Option<Self> {
        [Self::MatchCase, Self::MatchWord, Self::UseRegex]
            .into_iter()
            .find(|option| option.target() == *target)
    }
}
