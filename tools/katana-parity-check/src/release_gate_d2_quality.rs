use crate::release_gate::ReleaseGateAudit;

#[path = "release_gate_d2_quality_ci.rs"]
mod ci;
#[path = "release_gate_d2_docs.rs"]
mod docs;
#[path = "release_gate_d2_quality_preflight.rs"]
mod preflight;

impl ReleaseGateAudit {
    pub(super) fn validate_d2_quality_producers(
        ci_source: &str,
        preflight_source: &str,
        justfile: &str,
    ) -> Result<(), String> {
        for (source, aggregate, expected) in [
            (ci_source, "test", ci::CI_QUALITY),
            (preflight_source, "preflight", preflight::PREFLIGHT_QUALITY),
        ] {
            Self::validate_d2_producer_jobs(source, aggregate)?;
            let lines = source.lines().collect::<Vec<_>>();
            let body = Self::job_section(&lines, "quality")?;
            let preamble = body.iter().take_while(|line| **line != "    steps:");
            for line in preamble {
                if line.trim_start().starts_with("needs:") {
                    return Err(
                        "D2 quality producer must have no needs, including aggregate cycles".into(),
                    );
                }
                if line.trim_start().starts_with("if:") {
                    return Err("D2 quality producer job must remain unconditional".into());
                }
            }
            Self::validate_d2_job(source, "quality", expected)?;
        }
        Self::validate_d2_doc_routes(justfile)
    }

    fn validate_d2_producer_jobs(source: &str, aggregate: &str) -> Result<(), String> {
        let (_, jobs) = source
            .split_once("\njobs:\n")
            .ok_or("D2 missing jobs mapping")?;
        let mut names = jobs
            .lines()
            .filter_map(|line| {
                let name = line.strip_prefix("  ")?;
                if name.starts_with(char::is_whitespace) {
                    return None;
                }
                name.strip_suffix(':')
            })
            .collect::<Vec<_>>();
        names.sort_unstable();
        let mut expected = vec!["quality", "d2-native", aggregate];
        expected.sort_unstable();
        if names != expected {
            return Err("D2 caller must retain exactly its quality/native/aggregate jobs".into());
        }
        Ok(())
    }
}
