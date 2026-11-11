use crate::release_gate::ReleaseGateAudit;

pub(crate) struct GenericInteractionAnnotationCatalogAudit;

impl GenericInteractionAnnotationCatalogAudit {
    pub(crate) fn validate(assemble: &[&str]) -> Result<(), String> {
        validate_catalog_generation(assemble)?;
        validate_catalog_upload(assemble)?;
        validate_mapping_input_files(assemble)?;
        validate_mapping_input_upload(assemble)?;
        validate_catalog_ordering(assemble)
    }
}

fn validate_catalog_generation(assemble: &[&str]) -> Result<(), String> {
    let catalog =
        ReleaseGateAudit::step_section(assemble, "Emit generic interaction annotation catalog")?;
    let command = catalog
        .iter()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .join(" ");
    for expected in [
        "source-closure emit-generic-annotation-catalog",
        "--input artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/leaf-manifest.json",
        "--source-closure artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/source-closure.json",
        "--branches artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/branch-catalog.json",
        "--output target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/generic-interaction-annotation-catalog.json",
    ] {
        if !command.contains(expected) {
            return Err(format!(
                "source-closure generic interaction annotation catalog step is missing `{expected}`"
            ));
        }
    }
    Ok(())
}

fn validate_catalog_upload(assemble: &[&str]) -> Result<(), String> {
    let upload =
        ReleaseGateAudit::step_section(assemble, "Upload generic interaction annotation catalog")?;
    for expected in [
        "uses: actions/upload-artifact@v4",
        "name: source-closure-generic-interaction-annotations-${{ github.run_id }}",
        "path: katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/generic-interaction-annotation-catalog.json",
        "if-no-files-found: error",
    ] {
        if !upload.iter().any(|line| line.trim() == expected) {
            return Err(format!(
                "source-closure generic interaction annotation upload is missing `{expected}`"
            ));
        }
    }
    Ok(())
}

fn validate_catalog_ordering(assemble: &[&str]) -> Result<(), String> {
    let catalog_index = step_index(assemble, "Emit generic interaction annotation catalog")?;
    let upload_index = step_index(assemble, "Upload generic interaction annotation catalog")?;
    let files_index = step_index(assemble, "Validate source mapping input files")?;
    let mapping_input_index = step_index(assemble, "Upload source mapping input")?;
    let mapping_index = step_index(assemble, "Validate reviewed source mapping")?;
    if catalog_index < upload_index
        && upload_index < files_index
        && files_index < mapping_input_index
        && mapping_input_index < mapping_index
    {
        Ok(())
    } else {
        Err(
            "source-closure must upload the immutable mapping inputs before reviewed mapping validation"
                .to_string(),
        )
    }
}

fn validate_mapping_input_upload(assemble: &[&str]) -> Result<(), String> {
    let upload = ReleaseGateAudit::step_section(assemble, "Upload source mapping input")?;
    for expected in [
        "uses: actions/upload-artifact@v4",
        "name: source-closure-mapping-input-${{ github.run_id }}",
        "katana-language-editor/target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/generic-interaction-annotation-catalog.json",
        "katana-language-editor/artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/leaf-manifest.json",
        "katana-language-editor/artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/source-closure.json",
        "katana-language-editor/artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/branch-catalog.json",
        "katana-language-editor/artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/action-origins.json",
        "katana-language-editor/artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/source-derived-native-target.json",
        "katana-language-editor/artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/context-menu-target-manifest.json",
        "if-no-files-found: error",
    ] {
        if !upload.iter().any(|line| line.trim() == expected) {
            return Err(format!(
                "source-closure mapping input upload is missing `{expected}`"
            ));
        }
    }
    Ok(())
}

fn validate_mapping_input_files(assemble: &[&str]) -> Result<(), String> {
    let validation =
        ReleaseGateAudit::step_section(assemble, "Validate source mapping input files")?;
    validate_mapping_input_guard(validation)?;
    validate_mapping_input_paths(validation)
}

fn validate_mapping_input_guard(validation: &[&str]) -> Result<(), String> {
    for expected in [
        "run: |",
        "if [[ ! -f \"$required\" || -L \"$required\" || ! -s \"$required\" ]]; then",
        "printf 'Missing or invalid source mapping input: %s\\n' \"$required\" >&2",
        "exit 1",
    ] {
        if !validation.iter().any(|line| line.trim() == expected) {
            return Err(format!(
                "source-closure mapping input validation is missing `{expected}`"
            ));
        }
    }
    if validation.iter().any(|line| {
        let line = line.trim();
        line.starts_with("if:") || line.starts_with("continue-on-error:")
    }) {
        return Err(
            "source-closure mapping input validation must not be conditional or non-failing"
                .to_string(),
        );
    }
    Ok(())
}

fn validate_mapping_input_paths(validation: &[&str]) -> Result<(), String> {
    for expected in [
        "target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/generic-interaction-annotation-catalog.json",
        "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/leaf-manifest.json",
        "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/source-closure.json",
        "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/branch-catalog.json",
        "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/action-origins.json",
        "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/source-derived-native-target.json",
        "artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567/artifacts/context-menu-target-manifest.json",
    ] {
        let quoted = format!("\"{expected}\"");
        if !validation.iter().any(|line| {
            let line = line.trim();
            line.starts_with(&quoted) && (line.ends_with('\\') || line.ends_with("; do"))
        }) {
            return Err(format!(
                "source-closure mapping input validation is missing active path `{expected}`"
            ));
        }
    }
    Ok(())
}

fn step_index(lines: &[&str], step_name: &str) -> Result<usize, String> {
    let expected = format!("- name: {step_name}");
    lines
        .iter()
        .position(|line| line.trim() == expected)
        .ok_or_else(|| format!("source-closure `{step_name}` step is missing"))
}
