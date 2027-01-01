use super::super::generation::canonical;
use super::{ledger, model::Diagnostic};

pub(super) fn compare(bytes: &[u8], expected: &Diagnostic) -> Result<(), String> {
    let submitted: Diagnostic = serde_json::from_slice(bytes)
        .map_err(|error| format!("invalid membership diagnostic: {error}"))?;
    ledger::verify(&submitted.checker_ledger)?;
    if canonical(&submitted)? != bytes {
        return Err("membership diagnostic is not canonical JSON".into());
    }
    if canonical(expected)? != bytes {
        return Err(
            "membership diagnostic differs from independently reconstructed fixed SDK inputs"
                .into(),
        );
    }
    Ok(())
}
