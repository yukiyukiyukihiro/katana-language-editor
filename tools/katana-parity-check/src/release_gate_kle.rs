use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::{JUSTFILE, MOTION, MOTION_GATE};

impl ReleaseGateAudit {
    pub(crate) fn validate_kle_release_gate() -> Result<(), String> {
        let lines: Vec<&str> = JUSTFILE.lines().collect();
        Self::validate_kle_release_gate_from_lines(&lines)
    }

    pub(crate) fn validate_kle_release_gate_from_lines(lines: &[&str]) -> Result<(), String> {
        require_recipe_command(
            &Self::recipe_body_lines(lines, "kuc-contract-check")?,
            "{{CARGO}} run --locked -p kle-storybook -- --contract-preflight",
            "kuc-contract-check",
        )?;
        require_motion_recipe(lines, "storybook-motion-artifact-gate", MOTION_GATE)?;
        require_motion_recipe(lines, "storybook-motion-artifact", MOTION)?;

        let ast = Self::recipe_body_lines(lines, "ast-lint")?;
        for command in [
            "{{CARGO}} test -j {{JOBS}} -p kle-linter ast_linter --locked -- --nocapture",
            "{{CARGO}} test -j {{JOBS}} -p kle-linter --test ast_linter ast_linter_workspace_rules --locked -- --nocapture",
        ] {
            require_recipe_command(&ast, command, "ast-lint")?;
        }
        Ok(())
    }

    pub(crate) fn recipe_body_lines<'a>(
        lines: &'a [&'a str],
        recipe: &str,
    ) -> Result<Vec<&'a str>, String> {
        let header = format!("{recipe}:");
        let start = lines
            .iter()
            .position(|line| **line == header)
            .ok_or_else(|| format!("Justfile is missing {recipe} recipe"))?;
        let body = lines
            .iter()
            .skip(start + 1)
            .take_while(|line| {
                line.starts_with("    ") || line.starts_with('\t') || line.is_empty()
            })
            .copied()
            .collect::<Vec<_>>();
        body.iter()
            .any(|line| !line.trim().is_empty())
            .then_some(())
            .ok_or_else(|| format!("Justfile {recipe} recipe has no commands"))?;
        Ok(body)
    }
}

fn require_motion_recipe(lines: &[&str], name: &str, contract: &str) -> Result<(), String> {
    let header = format!("{name}:");
    let mut headers = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| **line == header);
    let body = ReleaseGateAudit::recipe_body_lines(lines, name)?;
    let expected = contract.lines().collect::<Vec<_>>();
    let header_offset = expected
        .iter()
        .position(|line| *line == header)
        .ok_or("missing reviewed motion header")?;
    let aligned = headers
        .next()
        .map(|(index, _)| index)
        .and_then(|index| index.checked_sub(header_offset))
        .is_some_and(|index| lines[index..].starts_with(&expected));
    let commands = body.iter().filter(|line| !line.trim().is_empty()).count();
    if !aligned || headers.next().is_some() || commands != expected.len() - header_offset - 1 {
        return Err(format!(
            "Justfile {name} must match reviewed recipe: {contract}"
        ));
    }
    Ok(())
}

fn require_recipe_command(body: &[&str], command: &str, recipe: &str) -> Result<(), String> {
    body.iter()
        .any(|line| line.trim() == command)
        .then_some(())
        .ok_or_else(|| format!("Justfile {recipe} recipe is missing `{command}`"))
}
