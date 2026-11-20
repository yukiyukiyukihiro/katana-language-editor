use serde::Serialize;

pub(super) fn digest(value: &impl Serialize) -> Result<String, String> {
    super::super::source::digest(value)
}

pub(super) fn family(value: &super::model::FamilyAbSource) -> Result<String, String> {
    digest(&(
        value.schema,
        &value.stage,
        value.execution_performed,
        value.profile_authenticated,
        value.terminal_proof_complete,
        &value.parents,
        &value.bundle,
        &value.commands,
        &value.selection,
        &value.legacy_owner_links,
    ))
}

pub(super) fn require_same<T: Serialize>(left: &T, right: &T) -> Result<(), String> {
    let encode = |value| serde_json::to_vec(value).map_err(|error| error.to_string());
    if encode(left)? != encode(right)? {
        return Err("family final bytes or structured parent differs".into());
    }
    Ok(())
}
