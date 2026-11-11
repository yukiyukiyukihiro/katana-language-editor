use super::{NO_LOCAL_CANDIDATES, Role, RoleEntry, TypedIdentity, exact_fact, typed_target};

struct DefinitionRole {
    requirement: &'static str,
    row: &'static str,
    occurrence: &'static str,
    ordinal: usize,
    definition: &'static str,
}

const REVIEWED_DEFINITIONS: &[DefinitionRole] = &[
    DefinitionRole {
        requirement: "text.tab-not-editor-indent",
        row: "sha256:705a45b7d8bab67d436075f94f3bf9d42988c174df161643ce9200997cfb9205",
        occurrence: "sha256:26b177826b036f2525641d93b6ca5bce8d0d0f2adb8f88cb8058aec009a151e1",
        ordinal: 4,
        definition: "sha256:c3aba3c3cca42fafb4c8b087ea3d721033fe4f896e71e2ad16b2fb23bca7bb02",
    },
    DefinitionRole {
        requirement: "clipboard.text-paste",
        row: "sha256:49c0282d7e9908ea000bdb87efa13ce9eed4b10cd706f6dfa960184fd0877994",
        occurrence: "sha256:a070ddb054d953f96b3fbfbd43819c74b5851b571e66eac004f3fb55a0ac101b",
        ordinal: 5,
        definition: "sha256:9d82a2febd2db168a237ff55f5b2c4d4f54b8a27bc383f845b11316d04adb764",
    },
    DefinitionRole {
        requirement: "clipboard.text-paste-readonly",
        row: "sha256:d5339333d3fd639681c72bd353adb92e13f397d1efd65e5ec4b28cc279624aad",
        occurrence: "sha256:922eec1d6c428882249d5517e60bdd1d054e472c5bdc3e3963fc75ab8d406f73",
        ordinal: 3,
        definition: "sha256:80a6c2e8b177de65d10d22f81c47bd3479ecf292261b5e3bb0e910475f43978e",
    },
];

pub(super) fn entries(definitions: &[TypedIdentity]) -> Result<Vec<RoleEntry>, String> {
    REVIEWED_DEFINITIONS
        .iter()
        .map(|reviewed| definition_entry(reviewed, definitions))
        .collect()
}

fn definition_entry(
    reviewed: &DefinitionRole,
    definitions: &[TypedIdentity],
) -> Result<RoleEntry, String> {
    let definition = exact_fact(
        definitions,
        reviewed.requirement,
        (reviewed.row, reviewed.occurrence),
        reviewed.definition,
    )?;
    if definition.occurrence_ordinal != reviewed.ordinal {
        return Err(format!(
            "reviewed external definition ordinal differs: {}",
            reviewed.requirement
        ));
    }
    Ok(RoleEntry {
        row_identity: reviewed.row.into(),
        requirement_id: reviewed.requirement.into(),
        occurrence_identity: reviewed.occurrence.into(),
        ordinal: reviewed.ordinal,
        ordered_candidate_set_sha256: NO_LOCAL_CANDIDATES.into(),
        expected_candidates: Vec::new(),
        targets: vec![typed_target(
            Role::ExternalDefinition,
            definition,
            reviewed.definition,
        )],
    })
}
