use super::{CANONICAL_USER_MANDATED_LEAVES, validate};

fn mutated_manifest(
    mutator: impl FnOnce(&mut serde_json::Value),
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut manifest = serde_json::from_slice(CANONICAL_USER_MANDATED_LEAVES)?;
    mutator(&mut manifest);
    Ok(serde_json::to_vec(&manifest)?)
}

pub(super) fn accepts_the_only_registered_user_mandated_extensions()
-> Result<(), Box<dyn std::error::Error>> {
    validate(CANONICAL_USER_MANDATED_LEAVES)?;
    Ok(())
}

pub(super) fn validates_the_repository_user_mandated_extension_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("docs/v0-1-0-user-mandated-leaves.json");
    validate(&std::fs::read(path)?)?;
    Ok(())
}

pub(super) fn rejects_a_direct_katana_ui_claim() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = mutated_manifest(|manifest| {
        manifest["extensions"][0]["katana_direct_ui_origin"] = serde_json::json!(true)
    })?;
    assert!(
        matches!(validate(&bytes), Err(error) if error.contains("must not claim a KatanA direct UI origin"))
    );
    Ok(())
}

pub(super) fn rejects_a_replace_all_host_route_claim() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = mutated_manifest(|manifest| {
        manifest["extensions"][1]["katana_host_route"]["action"] =
            serde_json::json!("AppAction::ReplaceAll")
    })?;
    assert!(
        matches!(validate(&bytes), Err(error) if error.contains("single-span KatanA ReplaceText resolver"))
    );
    Ok(())
}

pub(super) fn rejects_an_unregistered_or_out_of_order_extension()
-> Result<(), Box<dyn std::error::Error>> {
    let bytes = mutated_manifest(|manifest| {
        manifest["extensions"][0]["leaf_id"] = serde_json::json!("replace.everything")
    })?;
    assert!(matches!(validate(&bytes), Err(error) if error.contains("canonically ordered")));
    Ok(())
}
