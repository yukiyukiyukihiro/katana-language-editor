use serde::{Deserialize, Serialize};

use super::{artifact_model::SourceClosureArtifact, fingerprint::sha256_hex};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(crate) enum SourceAnchorEvidence {
    Captured {
        catalog: Box<super::source_anchor::model::SourceAnchorCatalog>,
    },
    NotCaptured {
        reason: String,
    },
}

impl SourceAnchorEvidence {
    pub(crate) fn not_captured(reason: &str) -> Self {
        Self::NotCaptured {
            reason: reason.into(),
        }
    }

    pub(crate) fn is_captured(&self) -> bool {
        matches!(self, Self::Captured { .. })
    }

    pub(in crate::source_closure) fn validate_sdk_authenticated(
        &self,
        source: &SourceClosureArtifact,
        source_bytes: &[u8],
        sdk: &super::fixed_reference::SdkSourceRoot,
    ) -> Result<(), String> {
        let Self::Captured { catalog } = self else {
            return Err("source anchors were not captured".into());
        };
        super::source_anchor::validation::CatalogValidator::validate_sdk_authenticated(
            catalog,
            source,
            source_bytes,
            sdk,
        )
    }

    pub(crate) fn validate(
        &self,
        source: &SourceClosureArtifact,
        source_closure_bytes: &[u8],
    ) -> Result<(), String> {
        match self {
            Self::NotCaptured { reason } if reason.trim().is_empty() => {
                Err("not_captured source anchors require a reason".into())
            }
            Self::NotCaptured { .. } => Ok(()),
            Self::Captured { catalog } => {
                if catalog.source_closure_sha256 != sha256_hex(source_closure_bytes) {
                    return Err("source anchor catalog source-closure bytes hash mismatch".into());
                }
                super::source_anchor::validation::CatalogValidator::validate_embedded_catalog(
                    catalog,
                    source,
                    source_closure_bytes,
                )
            }
        }
    }

    pub(crate) fn capture(
        source: &SourceClosureArtifact,
        source_closure_bytes: &[u8],
        katana_root: &std::path::Path,
    ) -> Result<Self, String> {
        let catalog = super::source_anchor::generation::CatalogGenerator::catalog_for_source(
            source,
            source_closure_bytes,
            katana_root,
        )?;
        Ok(Self::Captured {
            catalog: Box::new(catalog),
        })
    }
}
