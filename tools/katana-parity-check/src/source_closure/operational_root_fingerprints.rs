use super::super::operational_evidence::validate_hash;
use super::RootProvenance;

pub(super) fn validate_primary(root: &RootProvenance) -> Result<(), String> {
    for (value, name) in [
        (&root.katana_tree_fingerprint, "katana_tree_fingerprint"),
        (
            &root.katana_external_ui_fingerprint,
            "katana_external_ui_fingerprint",
        ),
        (
            &root.user_mandated_extensions_fingerprint,
            "user_mandated_extensions_fingerprint",
        ),
        (
            &root.source_universe_fingerprint,
            "source_universe_fingerprint",
        ),
        (
            &root.requirement_source_aliases_fingerprint,
            "requirement_source_aliases_fingerprint",
        ),
    ] {
        validate_hash(value, name)?;
    }
    Ok(())
}

pub(super) fn validate_release(root: &RootProvenance) -> Result<(), String> {
    for (value, name) in [
        (&root.kle_tree_fingerprint, "kle_tree_fingerprint"),
        (&root.kuc_tree_fingerprint, "kuc_tree_fingerprint"),
        (
            &root.release_profile_matrix_fingerprint,
            "release_profile_matrix_fingerprint",
        ),
        (&root.generator_fingerprint, "generator_fingerprint"),
    ] {
        validate_hash(value, name)?;
    }
    Ok(())
}
