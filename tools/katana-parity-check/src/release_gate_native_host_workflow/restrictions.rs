const FORBIDDEN: &[&str] = &[
    "KATANA_OPEN_WORKSPACE_",
    "KATANA_WORKSPACE_PATH",
    "KATANA_TARGET_PATH",
    "KATANA_NATIVE_TARGET",
    "KATANA_PID",
    "KATANA_COORDINATE",
    "continue-on-error:",
    "if: always()",
    "if-no-files-found: ignore",
    "if-no-files-found: warn",
    "|| true",
    "|| echo",
    "|| exit",
    "; exit 0",
    "if: cancelled()",
    "if: false",
    "exit 0",
];

pub(super) fn validate_native_job_restrictions(lines: &[&str]) -> Result<(), String> {
    reject_forbidden_native_fragments(lines)?;
    reject_native_environment_inputs(lines)?;
    reject_unprotected_native_triggers(lines)?;
    require_protected_dispatch_condition(lines)
}

fn reject_forbidden_native_fragments(lines: &[&str]) -> Result<(), String> {
    if let Some((_, forbidden)) = lines
        .iter()
        .flat_map(|line| FORBIDDEN.iter().map(move |forbidden| (*line, *forbidden)))
        .find(|(line, forbidden)| line.contains(forbidden))
    {
        return Err(format!(
            "source-closure native host E2E contains forbidden control or fallback structure `{forbidden}`"
        ));
    }
    Ok(())
}

fn reject_native_environment_inputs(lines: &[&str]) -> Result<(), String> {
    if lines.iter().any(|line| {
        let trimmed = line.trim();
        trimmed == "env:" || trimmed.starts_with("env:")
    }) {
        return Err(
            "source-closure native host E2E must not receive environment-variable inputs"
                .to_string(),
        );
    }
    Ok(())
}

fn reject_unprotected_native_triggers(lines: &[&str]) -> Result<(), String> {
    if lines.iter().any(|line| {
        let trimmed = line.trim();
        (trimmed.starts_with("push:")
            || trimmed.starts_with("pull_request:")
            || trimmed.contains("github.event_name == 'push'")
            || trimmed.contains("github.event_name == 'pull_request'"))
            && !trimmed.contains("workflow_dispatch")
    }) {
        return Err(
            "source-closure native host E2E must be protected workflow_dispatch-only".to_string(),
        );
    }
    Ok(())
}

fn require_protected_dispatch_condition(lines: &[&str]) -> Result<(), String> {
    let if_lines = lines
        .iter()
        .filter(|line| line.trim_start().starts_with("if:"))
        .map(|line| line.trim())
        .collect::<Vec<_>>();
    if if_lines
        != [
            "if: github.event_name == 'workflow_dispatch' && github.ref_protected && inputs.run_native_host_e2e == true",
        ]
    {
        return Err(
            "source-closure native host E2E must have exactly one protected workflow_dispatch condition"
                .to_string(),
        );
    }
    Ok(())
}
