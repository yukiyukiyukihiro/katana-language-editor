pub(super) fn validate(config: &str, strict_hook: &str, guard_hook: &str) -> Result<(), String> {
    crate::release_gate_hook::ReleaseGateHookAudit::validate_pre_push_hook_sources(
        config,
        strict_hook,
        guard_hook,
    )
}
