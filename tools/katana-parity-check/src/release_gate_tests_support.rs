pub(super) fn assert_error_contains(
    result: Result<(), String>,
    expected: &str,
) -> Result<(), String> {
    match result {
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) if error.contains(expected) => Ok(()),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

pub(super) fn validate_release_cleanup(justfile: &str) -> Result<(), String> {
    if !justfile.contains("release-check-clean-generated-artifacts:")
        || !justfile.contains("CACHEDIR.TAG")
        || !justfile.contains("Signature: 8a477f597d28d172789f06886806bc55")
    {
        return Err("release cleanup must verify Cargo's CACHEDIR.TAG signature".to_string());
    }
    if justfile.contains("{{CARGO}} clean --target-dir tools/kle-storybook/target") {
        return Err(
            "release cleanup must not unconditionally clean a target directory".to_string(),
        );
    }
    Ok(())
}
