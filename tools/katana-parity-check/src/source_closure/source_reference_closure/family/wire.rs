use crate::source_closure::static_command::{FamilySourceBundle, ValidatedFamilyCd};
use serde::{Deserialize, Serialize};

pub(super) const SCHEMA: &str = "kle.file-command-family-source.v1";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure::source_reference_closure) struct StoredFamily {
    pub(in crate::source_closure::source_reference_closure) schema: String,
    pub(in crate::source_closure::source_reference_closure) inputs: InputBundle,
    pub(in crate::source_closure::source_reference_closure) proof_json: String,
    execution_performed: bool,
    profile_authenticated: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure::source_reference_closure) struct InputBundle {
    pub(in crate::source_closure::source_reference_closure) fixed_revision: String,
    pub(in crate::source_closure::source_reference_closure) files: Vec<InputFile>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure::source_reference_closure) struct InputFile {
    pub(in crate::source_closure::source_reference_closure) path: String,
    pub(in crate::source_closure::source_reference_closure) sha256: String,
    pub(in crate::source_closure::source_reference_closure) bytes: Vec<u8>,
}

impl StoredFamily {
    pub(super) fn from_verified(value: &ValidatedFamilyCd) -> Result<Self, String> {
        let inputs = serde_json::from_str(&value.input_json()?).map_err(|e| e.to_string())?;
        Ok(Self {
            schema: SCHEMA.into(),
            inputs,
            proof_json: value.proof_json()?,
            execution_performed: false,
            profile_authenticated: false,
        })
    }

    pub(super) fn validate_header(&self) -> Result<(), String> {
        if self.schema != SCHEMA
            || self.proof_json.is_empty()
            || self.execution_performed
            || self.profile_authenticated
        {
            return Err("invalid source-only family schema or qualification".into());
        }
        Ok(())
    }

    pub(super) fn bundle(&self) -> Result<FamilySourceBundle, String> {
        self.validate_header()?;
        let bytes = serde_json::to_vec(&self.inputs).map_err(|e| e.to_string())?;
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())
    }

    pub(super) fn compare(&self, expected: &Self) -> Result<(), String> {
        self.validate_header()?;
        let actual = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        let expected = serde_json::to_vec(expected).map_err(|e| e.to_string())?;
        if actual != expected {
            return Err("stored family differs from all-six typed reconstruction".into());
        }
        Ok(())
    }
}
