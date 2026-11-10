use super::identity::FilenameSearchOption;
use katana_ui_core::egui::text_command_surface::KucDialogTarget;

#[test]
fn shared_keys_preserve_the_existing_opaque_protocol_exactly() {
    assert_eq!(
        super::FilenameDialogSession::mode_target(),
        KucDialogTarget::from_opaque_bytes(b"filename")
    );
    for (option, bytes) in [
        (FilenameSearchOption::MatchCase, b"match-case".as_slice()),
        (FilenameSearchOption::MatchWord, b"match-word".as_slice()),
        (FilenameSearchOption::UseRegex, b"use-regex".as_slice()),
    ] {
        let expected = KucDialogTarget::from_opaque_bytes(bytes);
        assert_eq!(option.target(), expected);
        assert_eq!(FilenameSearchOption::from_target(&expected), Some(option));
    }
}

#[test]
fn mode_unknown_and_similarly_spelled_targets_cannot_become_options() {
    for bytes in [
        b"filename".as_slice(),
        b"unknown".as_slice(),
        b"Match-case".as_slice(),
        b"match-case\0".as_slice(),
        b"match_word".as_slice(),
        b"".as_slice(),
    ] {
        let target = KucDialogTarget::from_opaque_bytes(bytes);
        assert_eq!(FilenameSearchOption::from_target(&target), None);
    }
}
