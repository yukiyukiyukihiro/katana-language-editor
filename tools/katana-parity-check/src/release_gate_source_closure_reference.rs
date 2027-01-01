use crate::release_gate::ReleaseGateAudit;

const FIXED_KATANA_SHA: &str = "4f6a6287c650a38633c7baeb544a92e739c68567";

impl ReleaseGateAudit {
    pub(crate) fn validate_fixed_source_closure_katana_checkout(
        lines: &[&str],
    ) -> Result<(), String> {
        let step = Self::step_section(lines, "Checkout fixed KatanA reference")?;
        for expected in [
            "uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "repository: HiroyukiFuruno/KatanA",
        ] {
            if !step.iter().any(|line| line.trim().starts_with(expected)) {
                return Err(format!("fixed KatanA checkout is missing `{expected}`"));
            }
        }
        if !step
            .iter()
            .any(|line| line.trim() == format!("ref: {FIXED_KATANA_SHA}"))
        {
            return Err("fixed KatanA checkout does not pin the required SHA".to_string());
        }
        Ok(())
    }
}
