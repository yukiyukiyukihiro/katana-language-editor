use std::path::{Component, Path};

use super::error::ProtocolError;

pub struct ProtocolPaths;

impl ProtocolPaths {
    pub fn relative_wire(root: &Path, path: &Path) -> Result<String, ProtocolError> {
        relative_wire(root, path)
    }
}

pub(super) fn validate_relative(value: &str) -> Result<(), ProtocolError> {
    /* WHY: componentsの正規化で空要素やドットが消える前に移植可能なwire表現を検査する。 */
    if value.is_empty()
        || value.contains(['\\', ':'])
        || value.bytes().any(|byte| byte.is_ascii_control())
    {
        return Err(ProtocolError::Invalid("invalid relative path"));
    }
    if value
        .split('/')
        .any(|component| component.is_empty() || component == "." || component == "..")
    {
        return Err(ProtocolError::Invalid("invalid relative path component"));
    }
    Ok(())
}

pub(super) fn relative_wire(root: &Path, path: &Path) -> Result<String, ProtocolError> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_error| ProtocolError::Invalid("result path is outside root"))?;
    let parts: Result<Vec<&str>, ProtocolError> = relative
        .components()
        .map(|component| {
            let Component::Normal(name) = component else {
                return Err(ProtocolError::Invalid(
                    "result path has a non-relative component",
                ));
            };
            name.to_str()
                .ok_or(ProtocolError::Invalid("result path is not UTF-8"))
        })
        .collect();
    let wire = parts?.join("/");
    validate_relative(&wire)?;
    Ok(wire)
}
