use super::super::{
    links::{
        placement::{contains, in_arm},
        program,
    },
    model::{CallLink, CommandProgram, ExpressionKind::MethodCall, SourceProgram},
};
use super::rules::{RULES, Rule};
use crate::source_closure::fingerprint::sha256_hex;

pub(in super::super) fn require(
    commands: &[CommandProgram],
    programs: &[SourceProgram],
    links: &[CallLink],
) -> Result<(), String> {
    if commands.len() != RULES.len() {
        return Err("dispatch route population differs".into());
    }
    for (command, rule) in commands.iter().zip(RULES) {
        if command.key != rule.key
            || command.registration.id != rule.id
            || command.program_ids != rule.programs
            || !contains(&command.dispatch, &command.pattern)
            || command.pattern.excerpt_sha256 != sha256_hex(rule.variant.as_bytes())
        {
            return Err(format!("dispatch route identity differs: {}", rule.id));
        }
        let source = dispatch_source(programs, command, rule, links)?;
        /* WHY: 各ルールの先頭は、継続や保存処理へ分岐する前の直接の呼び出し先。 */
        let target = rule.programs.first().ok_or("dispatch target missing")?;
        in_arm(source, &command.dispatch, target, links, MethodCall)?;
    }
    Ok(())
}

fn dispatch_source<'a>(
    programs: &'a [SourceProgram],
    command: &CommandProgram,
    rule: &Rule,
    links: &[CallLink],
) -> Result<&'a SourceProgram, String> {
    let primary = program(programs, "primary")?;
    match (rule.primary, &command.fallback) {
        (true, None) => Ok(primary),
        (false, Some(site)) => {
            in_arm(primary, site, "secondary", links, MethodCall)?;
            program(programs, "secondary")
        }
        _ => Err(format!("dispatch fallback differs: {}", rule.id)),
    }
}
