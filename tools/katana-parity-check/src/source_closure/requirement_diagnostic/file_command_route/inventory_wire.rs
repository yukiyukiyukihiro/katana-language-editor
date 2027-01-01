use super::{Command, Registration};
use crate::source_closure::requirement_reference_catalog::model::SyntaxEvidence;
use serde::{Serialize, Serializer};

/* WHY: 内部ownerの追加で、既存のreviewed command proofの4field wireを変更しない。 */
#[derive(Serialize)]
struct LegacyRegistration<'a> {
    path: &'a str,
    file_sha256: &'a str,
    inventory_extension: &'a SyntaxEvidence,
    commands: &'a [Command],
}

impl Serialize for Registration {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        LegacyRegistration {
            path: &self.path,
            file_sha256: &self.file_sha256,
            inventory_extension: &self.inventory_extension,
            commands: &self.commands,
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
#[path = "inventory_wire_tests.rs"]
mod tests;
