use serde::{Deserialize, Serialize};

use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    scan_state::ScanState,
};

mod authenticated;
mod generation;
mod model;
mod validation;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(crate) enum BranchScopeEvidence {
    Captured { catalog: Box<model::ScopeCatalog> },
    NotCaptured { reason: String },
}

impl BranchScopeEvidence {
    pub(crate) fn not_captured(reason: &str) -> Self {
        Self::NotCaptured {
            reason: reason.into(),
        }
    }

    pub(in crate::source_closure) fn validate_sdk_authenticated(
        &self,
        source: &SourceClosureArtifact,
        source_bytes: &[u8],
        branches: &BranchCatalogArtifact,
        sdk: &super::super::fixed_reference::SdkSourceRoot,
    ) -> Result<(), String> {
        let Self::Captured { catalog } = self else {
            return Err("branch scopes were not captured".into());
        };
        authenticated::validate(catalog, source, source_bytes, branches, sdk)
    }

    pub(crate) fn capture(
        source: &SourceClosureArtifact,
        source_bytes: &[u8],
        branches: &BranchCatalogArtifact,
        state: &ScanState,
        katana_root: &std::path::Path,
    ) -> Result<Self, String> {
        let catalog = generation::capture(source, source_bytes, branches, state, katana_root)?;
        validation::validate(&catalog, source, source_bytes, branches)?;
        Ok(Self::Captured {
            catalog: Box::new(catalog),
        })
    }

    pub(crate) fn validate(
        &self,
        source: &SourceClosureArtifact,
        source_bytes: &[u8],
        branches: &BranchCatalogArtifact,
    ) -> Result<(), String> {
        match self {
            Self::Captured { catalog } => {
                validation::validate(catalog, source, source_bytes, branches)
            }
            Self::NotCaptured { reason } if reason.trim().is_empty() => {
                Err("not_captured branch scopes require a reason".into())
            }
            Self::NotCaptured { .. } => Ok(()),
        }
    }

    pub(crate) fn is_captured(&self) -> bool {
        matches!(self, Self::Captured { .. })
    }
}

#[cfg(test)]
mod tests;
