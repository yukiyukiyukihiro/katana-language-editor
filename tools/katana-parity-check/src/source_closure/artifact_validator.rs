use super::requirement_reference_catalog::semantic_membership::canonical as semantic;

use super::artifact_paths::ArtifactPaths;
use super::context_menu_manifest;
use super::execution_validation;
use super::kle_release_gate;
use super::leaf_validation;
use super::load::LoadedArtifacts;
use super::root_validation;
use super::source_validation;

use self::storybook_media::validate_storybook_media;

mod sdk_authority;
#[path = "artifact_validator/storybook_media.rs"]
mod storybook_media;

pub use super::artifact_validation_mode::ArtifactValidationMode;

pub struct SourceClosureArtifactValidator;

impl SourceClosureArtifactValidator {
    pub fn validate(artifacts: &ArtifactPaths) -> Result<(), String> {
        Self::validate_for_mode(artifacts, ArtifactValidationMode::KleRelease)
    }

    pub fn validate_for_mode(
        artifacts: &ArtifactPaths,
        mode: ArtifactValidationMode,
    ) -> Result<(), String> {
        let context = semantic::ValidationContext::new()?;
        Self::validate_for_mode_with_context(artifacts, mode, &context)
    }

    pub(in crate::source_closure) fn validate_for_mode_with_context(
        artifacts: &ArtifactPaths,
        mode: ArtifactValidationMode,
        context: &semantic::ValidationContext,
    ) -> Result<(), String> {
        let loaded = LoadedArtifacts::from_paths(artifacts)?;
        let mut errors = Vec::new();
        validate_root_and_source(&loaded, &mut errors);
        validate_canonical_binding(&loaded, mode, context, &mut errors);
        validate_context_menu_manifest(&loaded, &mut errors);
        validate_execution_artifacts(artifacts, &loaded, mode, context, &mut errors);
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("\n"))
        }
    }
}

fn validate_execution_artifacts(
    artifacts: &ArtifactPaths,
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
    context: &semantic::ValidationContext,
    errors: &mut Vec<String>,
) {
    let leaf_ids = leaf_validation::validate(
        &loaded.action_origins,
        &loaded.branch_catalog,
        &loaded.leaf_manifest,
        mode,
        errors,
    );
    execution_validation::validate(
        &loaded.execution_record,
        &loaded.storybook,
        &loaded.leaf_manifest,
        &leaf_ids,
        mode,
        errors,
    );
    validate_storybook_media(&artifacts.storybook_artifacts, &loaded.storybook, errors);
    if mode == ArtifactValidationMode::KleRelease {
        let execution = kle_release_gate::validate(artifacts, loaded, context, errors);
        /* WHY: 再構築と照合を終えた実行証跡だけが収集時の未実行状態を補える。 */
        if execution.is_none() {
            errors.extend(
                loaded
                    .leaf_manifest
                    .canonical_binding
                    .release_completeness_errors(),
            );
        }
    }
}

fn validate_root_and_source(loaded: &LoadedArtifacts, errors: &mut Vec<String>) {
    root_validation::validate_root_consistency(
        [
            ("source-closure", &loaded.source_closure.root),
            ("action-origins", &loaded.action_origins.root),
            ("branch-catalog", &loaded.branch_catalog.root),
            ("leaf-manifest", &loaded.leaf_manifest.root),
            ("execution-record", &loaded.execution_record.root),
            ("storybook-artifacts", &loaded.storybook.root),
        ],
        errors,
    );
    root_validation::reject_static_leaf_claims(
        [
            ("source-closure", &loaded.source_closure.root),
            ("action-origins", &loaded.action_origins.root),
            ("branch-catalog", &loaded.branch_catalog.root),
            ("leaf-manifest", &loaded.leaf_manifest.root),
            ("execution-record", &loaded.execution_record.root),
            ("storybook-artifacts", &loaded.storybook.root),
        ],
        errors,
    );
    source_validation::validate(&loaded.source_closure, errors);
}

fn validate_canonical_binding(
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
    context: &semantic::ValidationContext,
    errors: &mut Vec<String>,
) {
    if let Err(error) = sdk_authority::validate(loaded, mode, context) {
        errors.push(format!("leaf-manifest SDK authority: {error}"));
    }
    if let Err(error) = sdk_authority::validate_canonical_binding(loaded, context) {
        errors.push(format!("leaf-manifest canonical binding: {error}"));
    }
    if let Err(error) = loaded
        .leaf_manifest
        .canonical_binding
        .validate_projection(&loaded.branch_catalog, &loaded.leaf_manifest.leafs)
    {
        errors.push(format!("leaf-manifest projection: {error}"));
    }
    if mode == ArtifactValidationMode::Full {
        errors.extend(
            loaded
                .leaf_manifest
                .canonical_binding
                .release_completeness_errors(),
        );
    }
}

fn validate_context_menu_manifest(loaded: &LoadedArtifacts, errors: &mut Vec<String>) {
    match (
        loaded.source_closure.context_menu_target_manifest.is_some(),
        loaded.context_menu_target_manifest.is_some(),
    ) {
        (true, false) => errors.push(
            "source-closure declares context-menu target manifest but the separate artifact is missing"
                .to_string(),
        ),
        (false, true) => errors.push(
            "separate context-menu target manifest is present but source-closure does not declare it"
                .to_string(),
        ),
        _ => {}
    }
    if let Some(manifest) = &loaded.context_menu_target_manifest
        && let Err(error) =
            context_menu_manifest::validate_manifest_contract(manifest, &loaded.source_closure.root)
    {
        errors.push(format!("context-menu-target-manifest: {error}"));
    }
}
