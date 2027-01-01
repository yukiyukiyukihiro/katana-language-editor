use serde::{Deserialize, Serialize};

use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    scan_state::ScanState,
};

mod authenticated;
mod generation;
mod model;
mod validation;
mod view;
pub(in crate::source_closure) use view::ValidatedScopeView;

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
        Ok(self
            .validated_view(source, source_bytes, branches)?
            .source_bytes())
    }

    pub(in crate::source_closure) fn validated_view<'s, 'i>(
        &'s self,
        source: &'i SourceClosureArtifact,
        source_bytes: &'i [u8],
        branches: &'i BranchCatalogArtifact,
    ) -> Result<ValidatedScopeView<'s, 'i>, String> {
        view::capture(self, source, source_bytes, branches)
    }

    pub(crate) fn is_captured(&self) -> bool {
        matches!(self, Self::Captured { .. })
    }

    #[cfg(test)]
    pub(in crate::source_closure) fn validated_branch_sites<'a>(
        &'a self,
        source: &SourceClosureArtifact,
        source_bytes: &[u8],
        branches: &BranchCatalogArtifact,
    ) -> Result<Vec<(&'a str, &'a crate::source_closure::edge_model::ClosureEdge)>, String> {
        self.validate(source, source_bytes, branches)?;
        let Self::Captured { catalog } = self else {
            return Err("branch relations require captured scopes".into());
        };
        /* WHY: このviewは元AST siteだけを返し、outcomesの意味分類を認定しない。 */
        Ok(catalog
            .branches
            .iter()
            .map(|row| (row.branch_id.as_str(), &row.edge))
            .collect())
    }
}

#[cfg(test)]
mod tests;
