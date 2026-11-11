use serde::{Deserialize, Serialize};

use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    scan_state::ScanState,
};

mod authenticated;
mod generation;
mod model;
mod validation;

pub(crate) type ValidatedScopeSourceBytes<'a> = (&'a str, &'a str, &'a str);

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(crate) enum BranchScopeEvidence {
    Captured { catalog: Box<model::ScopeCatalog> },
    NotCaptured { reason: String },
}

impl BranchScopeEvidence {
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

    pub(in crate::source_closure) fn validated_source_bytes<'a>(
        &'a self,
        source: &SourceClosureArtifact,
        source_bytes: &[u8],
        branches: &BranchCatalogArtifact,
    ) -> Result<Vec<ValidatedScopeSourceBytes<'a>>, String> {
        self.validate(source, source_bytes, branches)?;
        let Self::Captured { catalog } = self else {
            return Err("semantic capture requires validated branch-scope source bytes".into());
        };
        Ok(catalog
            .files
            .iter()
            .map(|file| {
                (
                    file.path.as_str(),
                    file.sha256.as_str(),
                    file.source_utf8.as_str(),
                )
            })
            .collect())
    }

    pub(crate) fn is_captured(&self) -> bool {
        matches!(self, Self::Captured { .. })
    }
}

#[cfg(test)]
mod tests;
