use crate::source_closure::{
    operational_evidence::{validate_hash, validate_relative_path},
    operational_input::EvidenceRef,
};
use std::collections::BTreeSet;

const CAPTURE_ID_PARTS: usize = 3;

pub(super) struct EvidenceCheck {
    pub(super) ids: BTreeSet<String>,
    pub(super) paths: BTreeSet<String>,
    pub(super) run: Option<String>,
}
impl EvidenceCheck {
    pub(super) fn record(&mut self, e: &EvidenceRef, runner: &str) -> Result<(), String> {
        validate_evidence_fields(e, runner)?;
        let run = capture_run(e)?;
        self.register(e, run)
    }

    fn register(&mut self, e: &EvidenceRef, run: &str) -> Result<(), String> {
        if self.run.as_ref().is_some_and(|old| old != run) {
            return Err("capture witness mixes capture runs".into());
        }
        self.run = Some(run.into());
        if !self.ids.insert(e.capture_id.clone()) || !self.paths.insert(e.path.clone()) {
            return Err("capture witness duplicate capture id or evidence path".into());
        }
        Ok(())
    }

    pub(super) fn tree(&mut self, items: &[EvidenceRef], fingerprint: &str) -> Result<(), String> {
        if items.is_empty()
            || !items.windows(2).all(|p| p[0].path < p[1].path)
            || EvidenceRef::set_fingerprint(items) != fingerprint
        {
            return Err("capture witness ordered evidence tree mismatch".into());
        }
        for e in items {
            self.record(e, "read-only-local-source")?;
        }
        Ok(())
    }
}

fn validate_evidence_fields(e: &EvidenceRef, runner: &str) -> Result<(), String> {
    validate_relative_path(&e.path)?;
    validate_hash(&e.sha256, "capture witness evidence")?;
    let placeholder = |s: &str| {
        matches!(
            s.trim().to_ascii_lowercase().as_str(),
            "" | "placeholder" | "todo" | "tbd" | "stub" | "dummy" | "default" | "unknown" | "n/a"
        )
    };
    if e.runner_label != runner
        || e.exit_status != 0
        || placeholder(&e.command_or_source)
        || placeholder(&e.capture_id)
        || placeholder(&e.runner_label)
    {
        return Err("capture witness evidence metadata mismatch".into());
    }
    Ok(())
}

fn capture_run(e: &EvidenceRef) -> Result<&str, String> {
    let mut parts = e.capture_id.splitn(CAPTURE_ID_PARTS, "::");
    if parts.next() != Some("run") {
        return Err("capture witness invalid run scope".into());
    }
    let run = parts.next().ok_or("capture witness run id missing")?;
    if run.trim().is_empty() || parts.next().is_none() {
        return Err("capture witness invalid run scope".into());
    }
    Ok(run)
}
