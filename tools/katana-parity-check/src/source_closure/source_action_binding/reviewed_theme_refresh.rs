use super::types::SourceActionFact;

const UPDATE: &str = "crates/katana-ui/src/shell_ui/shell_ui_update.rs";
const UPDATE_SHA: &str = "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80";
const DIAGRAMS: &str = "katana:crates/katana-ui/src/shell_ui/shell_ui_update.rs:162:34-162:60";
const DIAGNOSTICS: &str = "katana:crates/katana-ui/src/shell_ui/shell_ui_update.rs:173:42-173:89";
const IDLE: &str = "preview.diagram-cache-refresh.theme-idle";
const PENDING: &str = "preview.diagram-cache-refresh.theme-pending";

/* WHY: テーマ更新と診断のデバウンスは別のメソッドで、先行する操作を上書きしない。 */
pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    if fact.path != UPDATE || fact.sha256 != UPDATE_SHA {
        return true;
    }
    match (action, fact.span.as_str()) {
        ("RefreshDiagrams", DIAGRAMS) => requirement == IDLE,
        ("RefreshDiagnostics", DIAGNOSTICS) => ![IDLE, PENDING].contains(&requirement),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_update_only_queues_diagram_refresh_when_idle() {
        let mut fact = SourceActionFact {
            path: UPDATE.into(),
            sha256: UPDATE_SHA.into(),
            span: DIAGRAMS.into(),
        };
        assert!(accepts_requirement("RefreshDiagrams", &fact, IDLE));
        assert!(!accepts_requirement("RefreshDiagrams", &fact, PENDING));
        fact.span = DIAGNOSTICS.into();
        for id in [IDLE, PENDING] {
            assert!(!accepts_requirement("RefreshDiagnostics", &fact, id));
        }
    }
}
