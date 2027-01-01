use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::{
    SourceClosureWorkflowDocument, SourceClosureWorkflowGraph,
};
use crate::release_gate_sources::WORKSPACE_MANIFEST;

const KUC_DEPENDENCY_CHECKOUT: &str = "Checkout KUC dependency source";
const SOURCE_CLOSURE_KUC_JOB_COUNT: usize = 6;
const RELEASE_CHECKOUT: &str = "Checkout katana-ui-core";

impl ReleaseGateAudit {
    pub(crate) fn validate_source_closure_kuc_checkout_contract(
        graph: &SourceClosureWorkflowGraph<'_>,
    ) -> Result<(), String> {
        for (document, job_name) in source_closure_kuc_jobs() {
            let job = graph.job(document, job_name)?;
            validate_kuc_checkout(&job, job_name, KUC_DEPENDENCY_CHECKOUT)?;
        }
        Ok(())
    }
}

fn source_closure_kuc_jobs()
-> [(SourceClosureWorkflowDocument, &'static str); SOURCE_CLOSURE_KUC_JOB_COUNT] {
    [
        (SourceClosureWorkflowDocument::Generation, "capture-profile"),
        (
            SourceClosureWorkflowDocument::Generation,
            "assemble-validate-materialize",
        ),
        (
            SourceClosureWorkflowDocument::Consumer,
            "produce-consumer-profile",
        ),
        (
            SourceClosureWorkflowDocument::Consumer,
            "validate-joined-consumer",
        ),
        (SourceClosureWorkflowDocument::Consumer, "native-host-e2e"),
        (SourceClosureWorkflowDocument::HostEffect, "host-effect"),
    ]
}

fn validate_kuc_checkout(lines: &[&str], job_name: &str, name: &str) -> Result<(), String> {
    let step = ReleaseGateAudit::step_section(lines, name)
        .map_err(|_| format!("{job_name} job is missing `{name}` step"))?;
    let heading = format!("      - name: {name}");
    if lines.iter().filter(|line| **line == heading).count() != 1 {
        return Err(format!("{job_name} requires exactly one `{name}` step"));
    }
    require_checkout_body(step, &heading, job_name)
}

fn require_checkout_body(step: &[&str], heading: &str, job_name: &str) -> Result<(), String> {
    let tag = ReleaseGateAudit::workspace_kuc_version()?;
    let expected_ref = format!("          ref: v{tag}");
    let expected = [
        heading,
        "        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
        "        with:",
        "          repository: yukiyukiyukihiro/katana-ui-core",
        &expected_ref,
        "          path: katana-ui-core",
    ];
    let credential_policy =
        (job_name == "host-effect").then_some("          persist-credentials: false");
    let required = expected.into_iter().chain(credential_policy);
    /* WHY: 必須行の存在だけでは別のrefや実行しない条件が同じstepに混入できる。 */
    if !step
        .iter()
        .copied()
        .filter(|line| !line.trim().is_empty())
        .eq(required)
    {
        return Err(format!(
            "{job_name} requires an unconditional KUC checkout with ref: v{tag}"
        ));
    }
    Ok(())
}

impl ReleaseGateAudit {
    pub(crate) fn validate_release_kuc_checkout(release: &[&str]) -> Result<(), String> {
        validate_kuc_checkout(release, "release", RELEASE_CHECKOUT)?;
        let checkout = Self::exact_line_index(release, &format!("- name: {RELEASE_CHECKOUT}"));
        let gate = Self::exact_line_index(release, "- name: Release check");
        if checkout >= gate {
            return Err("KUC checkout must precede Release check".into());
        }
        Ok(())
    }

    pub(crate) fn workspace_kuc_version() -> Result<String, String> {
        let manifest: toml::Value = toml::from_str(WORKSPACE_MANIFEST)
            .map_err(|error| format!("failed to parse workspace manifest: {error}"))?;
        let version = manifest
            .get("workspace")
            .and_then(toml::Value::as_table)
            .and_then(|table| table.get("dependencies"))
            .and_then(toml::Value::as_table)
            .and_then(|table| table.get("katana-ui-core"))
            .and_then(toml::Value::as_table)
            .and_then(|table| table.get("version"))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| "workspace katana-ui-core dependency version is missing".to_string())?;
        version
            .strip_prefix('=')
            .filter(|version| !version.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| "workspace katana-ui-core dependency must be exact-pinned".to_string())
    }
}
