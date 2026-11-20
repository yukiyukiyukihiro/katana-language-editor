use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_artifact::CANONICAL_ARTIFACT_DIRECTORY;

pub(super) fn validate_commands(joined: &[&str]) -> Result<(), String> {
    let prepare = ReleaseGateAudit::step_section(joined, "Prepare consumer join destination")?;
    ReleaseGateAudit::exact_trimmed_line(prepare, "working-directory: katana-language-editor")?;
    ReleaseGateAudit::exact_trimmed_line(
        prepare,
        "run: mkdir -p artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567",
    )?;
    validate_final_join(joined)
}

pub(super) fn validate_join_order(joined: &[&str]) -> Result<(), String> {
    let mut next = 0;
    for name in [
        "Prepare consumer join destination",
        "Join verified consumer profiles",
        "Validate KLE release parity",
        "Upload assembled source-closure evidence",
    ] {
        let header = format!("      - name: {name}");
        let mut matches = joined
            .iter()
            .enumerate()
            .filter(|(_, line)| **line == header);
        let (index, _) = matches
            .next()
            .ok_or_else(|| format!("missing consumer join step: {name}"))?;
        if index < next || matches.next().is_some() {
            return Err(format!(
                "consumer join step is out of order or duplicated: {name}"
            ));
        }
        next = index + 1;
    }
    Ok(())
}

fn validate_final_join(joined: &[&str]) -> Result<(), String> {
    let join = ReleaseGateAudit::step_section(joined, "Join verified consumer profiles")?;
    for line in [
        "cargo run --locked -p katana-parity-check -- source-closure join-consumer-artifacts",
        "--input target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/leaf-manifest.json",
        "--source-closure target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/source-closure.json",
        "--branches target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/branch-catalog.json",
        "--mapping target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/generic-interaction-mapping.json",
        "--run-id \"${{ env.SOURCE_CLOSURE_RUN_ID }}\"",
        "--macos-artifact target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/consumer/macos-latest",
        "--windows-artifact target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/consumer/windows-latest",
        "--linux-artifact target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/consumer/ubuntu-latest",
    ] {
        ReleaseGateAudit::exact_trimmed_line(join, line)?;
    }
    ReleaseGateAudit::exact_trimmed_line(
        join,
        &format!("--output-dir {CANONICAL_ARTIFACT_DIRECTORY}"),
    )?;
    Ok(())
}
