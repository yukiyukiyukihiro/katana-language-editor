use super::ActualReferenceBinding;
use crate::source_closure::fingerprint::sha256_hex;

const EXTERNAL_UI_LOCK_PATH: &str = "provenance/external-ui/KatanA-Cargo.lock";

impl ActualReferenceBinding<'_> {
    pub(crate) fn read_external_ui_lock(&self) -> Result<Vec<u8>, String> {
        let bytes = self.sdk_source_root.read("Cargo.lock")?;
        let mut evidence = self
            .input()
            .root
            .evidence
            .katana_external_ui
            .iter()
            .filter(|entry| entry.path == EXTERNAL_UI_LOCK_PATH);
        let entry = evidence
            .next()
            .ok_or_else(|| format!("missing external UI lock evidence: {EXTERNAL_UI_LOCK_PATH}"))?;
        if evidence.next().is_some() {
            return Err(format!(
                "duplicate external UI lock evidence: {EXTERNAL_UI_LOCK_PATH}"
            ));
        }
        if entry.sha256 != sha256_hex(&bytes) {
            return Err(format!(
                "fixed SDK external UI lock differs from evidence: {EXTERNAL_UI_LOCK_PATH}"
            ));
        }
        Ok(bytes)
    }
}
