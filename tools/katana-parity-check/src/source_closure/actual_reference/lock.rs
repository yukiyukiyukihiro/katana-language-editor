use super::ActualReferenceBinding;
use crate::source_closure::external_ui_dependency::{
    ARCHIVE_EVIDENCE_PATH, verify_archive_evidence_digest,
};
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
        self.verify_external_ui_archive(&bytes)?;
        Ok(bytes)
    }

    fn verify_external_ui_archive(&self, lock: &[u8]) -> Result<(), String> {
        let archive = self
            .input()
            .root
            .evidence
            .katana_external_ui
            .iter()
            .find(|entry| entry.path == ARCHIVE_EVIDENCE_PATH);
        /* WHY: 固定済みの旧証跡にはアーカイブが含まれていない。 */
        if let Some(entry) = archive {
            verify_archive_evidence_digest(lock, &entry.sha256)?;
        }
        Ok(())
    }
}
