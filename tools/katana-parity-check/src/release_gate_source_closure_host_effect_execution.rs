use crate::release_gate::ReleaseGateAudit;

const JOB_PROPERTY_INDENT: usize = 4;

pub(super) fn validate(workflow: &[&str], host: &[&str], compare: &[&str]) -> Result<(), String> {
    reject_inherited_controls(workflow, 0, "workflow", &["defaults", "<<"])?;
    reject_inherited_controls(host, JOB_PROPERTY_INDENT, "host-effect", &["if", "<<"])?;
    reject_inherited_controls(
        compare,
        JOB_PROPERTY_INDENT,
        "compare-profiles",
        &["if", "defaults", "<<"],
    )?;
    require_host_defaults(host)?;
    producer_step(host, "Capture host effect", "capture", None)?;
    producer_step(host, "Verify host effect", "verify", Some("verify"))?;
    compare_step(compare)
}

fn require_host_defaults(host: &[&str]) -> Result<(), String> {
    let start = host_defaults_start(host)?;
    let actual = defaults_block(host, start);
    if actual
        == [
            "    defaults:",
            "      run:",
            "        working-directory: katana-language-editor",
        ]
    {
        Ok(())
    } else {
        Err("KLE Host Effect defaults must bind only the canonical working-directory".to_owned())
    }
}

fn host_defaults_start(host: &[&str]) -> Result<usize, String> {
    let starts = host
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let key = line
                .trim()
                .split_once(':')
                .map(|(key, _)| key.trim().trim_matches(['\'', '"']));
            (indent(line) == JOB_PROPERTY_INDENT && key == Some("defaults")).then_some(index)
        })
        .collect::<Vec<_>>();
    if starts.len() != 1 {
        return Err(
            "KLE Host Effect requires exactly one canonical host defaults block".to_owned(),
        );
    }
    Ok(starts[0])
}

fn defaults_block<'a>(host: &[&'a str], start: usize) -> Vec<&'a str> {
    let end = host
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| !line.trim().is_empty() && indent(line) <= JOB_PROPERTY_INDENT)
        .map_or(host.len(), |(index, _)| index);
    host[start..end]
        .iter()
        .map(|line| line.trim_end())
        .filter(|line| !line.is_empty())
        .collect()
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn reject_inherited_controls(
    lines: &[&str],
    indent: usize,
    name: &str,
    forbidden: &[&str],
) -> Result<(), String> {
    for line in lines {
        if self::indent(line) != indent {
            continue;
        }
        if let Some((key, _)) = line.trim().split_once(':') {
            let key = key.trim().trim_matches(['\'', '"']);
            if forbidden.contains(&key) {
                return Err(format!(
                    "KLE Host Effect `{name}` rejects execution control `{key}`"
                ));
            }
        }
    }
    Ok(())
}

fn producer_step(
    host: &[&str],
    name: &str,
    operation: &str,
    id: Option<&str>,
) -> Result<(), String> {
    let actual = required_step(host, name)?;
    let mut expected = vec![format!("      - name: {name}")];
    if let Some(id) = id {
        expected.push(format!("        id: {id}"));
    }
    let command = format!("python scripts/testing/kle_host_workflow_producer.py {operation}");
    let mut inline = expected.clone();
    inline.push(format!("        run: {command}"));
    expected.extend(["        run: |".to_owned(), format!("          {command}")]);
    if actual == inline || actual == expected {
        Ok(())
    } else {
        Err(format!(
            "KLE Host Effect `{name}` must use the unconditional canonical run binding"
        ))
    }
}

fn compare_step(compare: &[&str]) -> Result<(), String> {
    let name = "Check same-attempt identity agreement";
    let actual = required_step(compare, name)?;
    let expected = [
        "      - name: Check same-attempt identity agreement",
        "        shell: bash",
        "        env:",
        "          LINUX: ${{ needs.host-effect.outputs.linux }}",
        "          MACOS: ${{ needs.host-effect.outputs.macos }}",
        "          WINDOWS: ${{ needs.host-effect.outputs.windows }}",
        "        run: |",
        "          [[ \"$LINUX\" =~ ^${GITHUB_RUN_ID}:${GITHUB_RUN_ATTEMPT}:sha256:[0-9a-f]{64}$ ]]",
        "          [[ \"$LINUX\" == \"$MACOS\" && \"$LINUX\" == \"$WINDOWS\" ]]",
    ];
    if actual == expected {
        Ok(())
    } else {
        Err("KLE Host Effect compare must execute the unconditional identity run block".to_owned())
    }
}

fn required_step<'a>(lines: &[&'a str], name: &str) -> Result<Vec<&'a str>, String> {
    let header = format!("      - name: {name}");
    if lines.iter().filter(|line| **line == header).count() != 1 {
        return Err(format!(
            "KLE Host Effect requires exactly one `{name}` step"
        ));
    }
    let step = ReleaseGateAudit::step_section(lines, name)
        .map_err(|error| format!("KLE Host Effect `{name}`: {error}"))?;
    Ok(step
        .iter()
        .map(|line| line.trim_end())
        .filter(|line| !line.is_empty())
        .collect())
}
