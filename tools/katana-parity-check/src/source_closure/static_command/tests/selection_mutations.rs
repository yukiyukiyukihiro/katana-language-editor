use super::super::{owners, pins, registration, selection, source::VerifiedSourceBytes};
use super::cases::{self, change, change_last};

pub(super) struct SelectionInputs<'a> {
    context: &'a str,
    keys: &'a str,
    shortcuts: &'a str,
    os: &'a str,
}

pub(super) fn selection_inputs(bytes: &VerifiedSourceBytes) -> Result<SelectionInputs<'_>, String> {
    Ok(SelectionInputs {
        context: bytes.text(pins::CONTEXT)?,
        keys: bytes.text(pins::KEYS)?,
        shortcuts: bytes.text(pins::SHORTCUTS)?,
        os: bytes.text(pins::OS_SETTINGS)?,
    })
}

pub(super) fn assert_loop_mutation_rejected(
    bytes: &VerifiedSourceBytes,
    inputs: &SelectionInputs<'_>,
) -> Result<(), String> {
    let loop_mutation = change_last(
        inputs.shortcuts,
        "if let Some(custom) = os_bindings.get(cmd.id)",
        "if false",
    )?;
    assert_selection_rejected(
        bytes,
        inputs.context,
        inputs.keys,
        &loop_mutation,
        inputs.os,
    )
}

pub(super) fn assert_context_mutations_rejected(
    bytes: &VerifiedSourceBytes,
    inputs: &SelectionInputs<'_>,
) -> Result<(), String> {
    for predicate in [
        "Self::is_recording(ctx)",
        "Self::is_modal_active(state)",
        "Self::is_editor_focused(state, ctx)",
        "Self::is_preview_focused(state)",
    ] {
        assert_selection_rejected(
            bytes,
            &cases::false_context_condition(inputs.context, predicate)?,
            inputs.keys,
            inputs.shortcuts,
            inputs.os,
        )?;
    }
    Ok(())
}

pub(super) fn assert_parser_mutation_rejected(
    bytes: &VerifiedSourceBytes,
    inputs: &SelectionInputs<'_>,
) -> Result<(), String> {
    assert_selection_rejected(
        bytes,
        inputs.context,
        &change(inputs.keys, "key = parse_key(&p)", "key = None"),
        inputs.shortcuts,
        inputs.os,
    )
}

fn assert_selection_rejected(
    bytes: &VerifiedSourceBytes,
    context: &str,
    keys: &str,
    shortcuts: &str,
    os: &str,
) -> Result<(), String> {
    assert!(
        selection::derive_text(context, keys, shortcuts, os, registration::derive(bytes)?).is_err()
    );
    Ok(())
}

pub(super) fn assert_owner_mutations_rejected(
    bytes: &VerifiedSourceBytes,
    inputs: &SelectionInputs<'_>,
) -> Result<(), String> {
    let broken_receiver = change(
        inputs.shortcuts,
        "use crate::shell::KatanaApp;",
        "use crate::shell::OtherApp;",
    );
    assert_owner_mutation(bytes, &broken_receiver)?;
    let broken_import = change(
        inputs.shortcuts,
        "use super::shortcut_keys::ShortcutKeyOps;",
        "use super::other_keys::ShortcutKeyOps;",
    );
    assert_owner_mutation(bytes, &broken_import)?;
    assert_dispatch_import_mutation_rejected(bytes, inputs.shortcuts)?;
    assert_document_reexport_mutation_rejected(bytes, inputs.shortcuts)
}

fn assert_owner_mutation(bytes: &VerifiedSourceBytes, shortcuts: &str) -> Result<(), String> {
    assert!(
        owners::resolved_route_text(
            shortcuts,
            bytes.text(pins::DISPATCH)?,
            bytes.text(pins::DOCUMENT)?
        )
        .is_err()
    );
    Ok(())
}

fn assert_dispatch_import_mutation_rejected(
    bytes: &VerifiedSourceBytes,
    shortcuts: &str,
) -> Result<(), String> {
    let broken_dispatch_import = change(
        bytes.text(pins::DISPATCH)?,
        "use crate::app_state::*;",
        "use crate::other_state::*;",
    );
    assert!(
        owners::resolved_route_text(
            shortcuts,
            &broken_dispatch_import,
            bytes.text(pins::DOCUMENT)?
        )
        .is_err()
    );
    Ok(())
}

fn assert_document_reexport_mutation_rejected(
    bytes: &VerifiedSourceBytes,
    shortcuts: &str,
) -> Result<(), String> {
    let broken_reexport = change(
        bytes.text(pins::DOCUMENT)?,
        "pub(crate) use super::document_contract::DocumentOps;",
        "pub(crate) use super::other_contract::DocumentOps;",
    );
    assert!(
        owners::resolved_route_text(shortcuts, bytes.text(pins::DISPATCH)?, &broken_reexport)
            .is_err()
    );
    Ok(())
}
