use super::{FILE_COMMANDS, INVENTORY, SHORTCUTS, UPDATE, anchor};
pub(in crate::source_closure) fn file_command_reference_route(
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    use super::super::reviewed_source::{required_source, verify_available_sources};

    verify_available_sources(SOURCES, sources)?;
    anchor::verify(
        required_source(sources, FILE_COMMANDS)?,
        required_source(sources, INVENTORY)?,
        required_source(sources, SHORTCUTS)?,
        required_source(sources, UPDATE)?,
    )?;
    Ok(())
}

use super::super::reviewed_source::SourcePin;
const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: INVENTORY,
        sha256: "sha256:d58148bb43e2c8bbde804bd0761053dff216faa09a28f38c8ef4571ba7006f85",
        lines: &[],
    },
    SourcePin {
        path: SHORTCUTS,
        sha256: "sha256:6301928e5f5b6069d18f8e68e54a6ff3ad1ff6ca50588e100950d8a113f37a8d",
        lines: &[],
    },
    SourcePin {
        path: UPDATE,
        sha256: "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
        lines: &[],
    },
];
