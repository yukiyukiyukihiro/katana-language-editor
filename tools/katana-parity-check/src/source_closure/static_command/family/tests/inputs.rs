use super::super::{inputs::FamilySourceBundle, pins};
use super::support::sdk;
use crate::source_closure::fingerprint::sha256_raw_hex;

#[test]
fn fixed_sdk_supplies_all_43_inputs_and_preserves_legacy_33_pins() -> Result<(), String> {
    let sdk = sdk()?;
    let bundle = FamilySourceBundle::capture(&sdk)?;
    assert_eq!(bundle.files.len(), pins::INPUT_COUNT);
    let legacy = super::super::super::pins::FILES;
    assert_eq!(legacy.len(), pins::LEGACY_COUNT);
    for (file, (path, sha)) in bundle.files.iter().zip(legacy) {
        assert_eq!(file.path, *path);
        assert_eq!(file.sha256, *sha);
    }
    bundle.verify(&[])?;
    bundle.require_sdk(&sdk)
}

#[test]
fn every_input_rejects_changed_bytes_even_with_rehashed_metadata() -> Result<(), String> {
    let original = FamilySourceBundle::capture(&sdk()?)?;
    let wire = serde_json::to_vec(&original).map_err(|error| error.to_string())?;
    for index in 0..pins::INPUT_COUNT {
        let mut bundle: FamilySourceBundle =
            serde_json::from_slice(&wire).map_err(|error| error.to_string())?;
        let file = bundle.files.get_mut(index).ok_or("missing input")?;
        file.bytes.push(b' ');
        file.sha256 = sha256_raw_hex(&file.bytes);
        assert!(bundle.verify(&[]).is_err());
    }
    Ok(())
}

#[test]
fn missing_duplicate_extra_foreign_order_and_revision_fail_closed() -> Result<(), String> {
    let wire = serde_json::to_value(FamilySourceBundle::capture(&sdk()?)?)
        .map_err(|error| error.to_string())?;
    for kind in [
        "missing",
        "duplicate",
        "extra",
        "foreign",
        "order",
        "revision",
    ] {
        let mut changed = wire.clone();
        mutate(&mut changed, kind)?;
        assert_ne!(changed, wire);
        let bundle: FamilySourceBundle =
            serde_json::from_value(changed).map_err(|error| error.to_string())?;
        assert!(bundle.verify(&[]).is_err(), "{kind}");
    }
    Ok(())
}

fn mutate(wire: &mut serde_json::Value, kind: &str) -> Result<(), String> {
    let files = wire["files"].as_array_mut().ok_or("missing files")?;
    let first = files.first().ok_or("missing input")?.clone();
    match kind {
        "missing" => {
            files.pop();
        }
        "duplicate" => {
            let last = files.last_mut().ok_or("missing last")?;
            *last = first;
        }
        "extra" => files.push(first),
        "foreign" => files.first_mut().ok_or("missing first")?["path"] = "foreign.rs".into(),
        "order" => files.swap(0, 1),
        "revision" => wire["fixed_revision"] = "foreign".into(),
        _ => return Err("unknown mutation".into()),
    }
    Ok(())
}

#[test]
fn overlapping_authenticated_scope_requires_exact_bytes_and_rejects_duplicates()
-> Result<(), String> {
    let bundle = FamilySourceBundle::capture(&sdk()?)?;
    let file = bundle.files.first().ok_or("missing first source")?;
    let text = std::str::from_utf8(&file.bytes).map_err(|error| error.to_string())?;
    let hash = format!("sha256:{}", file.sha256);
    let scope = (file.path.as_str(), hash.as_str(), text);
    bundle.verify(&[scope])?;
    assert!(bundle.verify(&[scope, scope]).is_err());
    assert!(
        bundle
            .verify(&[(scope.0, scope.1, "fn changed() {}")])
            .is_err()
    );
    assert!(bundle.verify(&[(scope.0, "sha256:foreign", text)]).is_err());
    Ok(())
}

#[test]
fn explicit_source_provider_error_is_not_replaced_by_default_sdk() {
    let result = FamilySourceBundle::capture_with(|path| Err(format!("provider failed: {path}")));
    assert!(matches!(result, Err(error) if error.starts_with("provider failed:")));
}
