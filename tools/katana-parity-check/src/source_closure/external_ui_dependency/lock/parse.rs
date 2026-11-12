use serde_json::Value;

use super::super::super::fingerprint::sha256_hex;
use super::super::PACKAGE;
use super::LockPackage;

pub(in crate::source_closure::external_ui_dependency) fn parse_lock(
    bytes: &[u8],
    unresolved: &mut Vec<String>,
) -> Option<LockPackage> {
    parse_named_lock(bytes, PACKAGE, unresolved)
}

pub(in crate::source_closure::external_ui_dependency) fn parse_named_lock(
    bytes: &[u8],
    name: &str,
    unresolved: &mut Vec<String>,
) -> Option<LockPackage> {
    let value: Value = match toml::from_slice(bytes) {
        Ok(value) => value,
        Err(error) => {
            unresolved.push(format!("fixed-reference Cargo.lock parse failure: {error}"));
            return None;
        }
    };
    let package = unique_package(&value, name, unresolved)?;
    let (version, source, checksum) = package_fields(package, name, unresolved);
    Some(LockPackage {
        version,
        source,
        checksum,
        lock_sha256: sha256_hex(bytes),
    })
}

fn package_fields(
    package: &Value,
    name: &str,
    unresolved: &mut Vec<String>,
) -> (String, String, String) {
    let version = package
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let source = package
        .get("source")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let checksum = package
        .get("checksum")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if version.is_empty() || source.is_empty() || checksum.is_empty() {
        unresolved.push(format!(
            "{name} lock package lacks fixed version/source/checksum evidence"
        ));
    }
    (version.into(), source.into(), checksum.into())
}

fn unique_package<'a>(
    value: &'a Value,
    name: &str,
    unresolved: &mut Vec<String>,
) -> Option<&'a Value> {
    let packages = value.get("package").and_then(Value::as_array);
    let matches = packages
        .into_iter()
        .flatten()
        .filter(|package| package.get("name").and_then(Value::as_str) == Some(name))
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        unresolved.push(format!(
            "{name} package is {} in fixed-reference Cargo.lock; exactly one is required",
            if matches.is_empty() {
                "missing".into()
            } else {
                matches.len().to_string()
            }
        ));
        return None;
    }
    Some(matches[0])
}
