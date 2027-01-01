use serde::{Deserialize, Deserializer, de::Error};

use crate::source_closure::root_model::ManifestRoot;

pub(super) fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<ManifestRoot, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    let root: ManifestRoot = serde_json::from_value(value.clone()).map_err(D::Error::custom)?;
    let encoded = serde_json::to_value(&root).map_err(D::Error::custom)?;
    if encoded != value {
        return Err(D::Error::custom(
            "non-exact ManifestRoot fields in diagnostic catalog",
        ));
    }
    Ok(root)
}
