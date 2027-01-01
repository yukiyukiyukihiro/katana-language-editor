use super::{INVENTORY, command_dispatch, inventory};
use crate::source_closure::fingerprint::sha256_hex;

pub(in crate::source_closure) const COMMAND_SOURCE_SHA256: &str =
    "sha256:4b42897d9d20a68100a9dd39f658a2edcc827cf4335f29aa9fcf47e66eea7984";

const SOURCE_PATHS: &[&str] = &[
    INVENTORY,
    "crates/katana-ui/src/state/command_inventory/app_commands.rs",
    "crates/katana-ui/src/state/command_inventory/file_commands.rs",
    "crates/katana-ui/src/state/command_inventory/view_commands.rs",
    "crates/katana-ui/src/state/command_inventory/help_commands.rs",
    "crates/katana-ui/src/state/command_inventory/edit_commands.rs",
    "crates/katana-ui/src/app/action/dispatch.rs",
    "crates/katana-ui/src/app/action/dispatch_secondary.rs",
    "crates/katana-ui/src/app/action/dispatch_tertiary.rs",
];

pub(in crate::source_closure) fn capture_command_source(
    sources: &[(&str, &str, &str)],
    complete_reviewed_ui: bool,
) -> Result<Option<String>, String> {
    if !complete_reviewed_ui
        || !SOURCE_PATHS
            .iter()
            .all(|required| sources.iter().any(|(path, _, _)| path == required))
    {
        return Ok(None);
    }
    let read = |key: &str| {
        sources
            .iter()
            .find(|(path, _, _)| *path == key)
            .map(|(_, _, text)| (*text).to_owned())
            .ok_or_else(|| format!("fixed command source missing: {key}"))
    };
    let registered = inventory::capture(&read(INVENTORY)?, read)?;
    let dispatch = command_dispatch::capture(&registered, read)?;
    let bytes = serde_json::to_vec(&(&registered, &dispatch)).map_err(|error| error.to_string())?;
    let digest = sha256_hex(&bytes);
    if digest != COMMAND_SOURCE_SHA256 {
        return Err("fixed command inventory and dispatch source differ from review".into());
    }
    Ok(Some(digest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_closure::fixed_reference::{SdkSourceRoot, fixed_reference_root};

    #[test]
    fn reviewed_command_proof_reconstructs_from_fixed_source_and_requires_full_inventory()
    -> Result<(), String> {
        let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
        let texts = SOURCE_PATHS
            .iter()
            .map(|path| String::from_utf8(sdk.read(path)?).map_err(|error| error.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        let sources = SOURCE_PATHS
            .iter()
            .zip(&texts)
            .map(|(path, text)| (*path, "", text.as_str()))
            .collect::<Vec<_>>();
        assert_eq!(
            capture_command_source(&sources, true)?.as_deref(),
            Some(COMMAND_SOURCE_SHA256)
        );
        assert_eq!(capture_command_source(&sources, false)?, None);
        assert_eq!(capture_command_source(&sources[1..], true)?, None);
        Ok(())
    }
}
