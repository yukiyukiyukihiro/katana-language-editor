#![cfg(test)]

use super::super::super::{
    dispatch::routes::require,
    model::{CallLink, CommandProgram, FamilyCdSource},
};
use super::fixture;

#[test]
fn registered_commands_require_their_own_dispatch_edges() -> Result<(), String> {
    fixture::with_positive(|checked, _| {
        let source = &mut checked.evidence;
        require(&source.commands, &source.programs, &source.links)?;
        assert_eq!(source.commands.len(), 6);
        for command in &source.commands {
            let expected = command.program_ids.first().ok_or("missing handler")?;
            let calls = source.links.iter().filter(|link| {
                link.to == *expected
                    && link.call.path == command.dispatch.path
                    && link.call.bytes.start > command.dispatch.bytes.start
                    && link.call.bytes.end <= command.dispatch.bytes.end
            });
            assert_eq!(calls.count(), 1, "{}", command.registration.id);
        }
        reject_close_substitution(source)?;
        reject_secondary_drift(source)?;
        reject_foreign_call(source)?;
        require(&source.commands, &source.programs, &source.links)?;
        reject_workspace_substitution(checked)?;
        reject_temporary_substitution(checked)
    })
}

fn reject_close_substitution(source: &mut FamilyCdSource) -> Result<(), String> {
    let close = source
        .commands
        .iter()
        .find(|entry| entry.registration.id == "file.close_document")
        .ok_or("close route missing")?;
    let mut candidates = source
        .links
        .iter()
        .enumerate()
        .filter(|(_, link)| link.from == "primary" && link.to == "close_document");
    let first = candidates.next().ok_or("first close call missing")?;
    let second = candidates.next().ok_or("second close call missing")?;
    assert!(candidates.next().is_none());
    let (active, other) = if first.1.call.bytes.start > close.dispatch.bytes.start
        && first.1.call.bytes.end <= close.dispatch.bytes.end
    {
        (first, second)
    } else {
        (second, first)
    };
    let (index, active) = active;
    let (_, other) = other;
    assert_eq!(active.call.excerpt_sha256, other.call.excerpt_sha256);
    assert_ne!(active.call.bytes, other.call.bytes);
    let other_site = other.call.clone();
    let original = std::mem::replace(
        &mut source.links.get_mut(index).ok_or("close missing")?.call,
        other_site,
    );
    fixture::error(
        require(&source.commands, &source.programs, &source.links),
        "dispatch arm call",
    );
    let restored = source.links.get_mut(index).ok_or("close missing")?;
    restored.call = original;
    Ok(())
}

fn reject_secondary_drift(source: &mut FamilyCdSource) -> Result<(), String> {
    let secondary = |entry: &&mut CommandProgram| entry.registration.id == "file.restore_closed";
    let entry = source
        .commands
        .iter_mut()
        .find(secondary)
        .ok_or("restore route missing")?;
    let fallback = entry.fallback.take().ok_or("restore fallback missing")?;
    fixture::error(
        require(&source.commands, &source.programs, &source.links),
        "dispatch fallback",
    );
    let entry = source
        .commands
        .iter_mut()
        .find(secondary)
        .ok_or("restore route missing")?;
    entry.fallback = Some(fallback);
    let edge = source
        .links
        .iter()
        .find(|link| link.from == "primary" && link.to == "secondary")
        .ok_or("fallback call missing")?;
    source.links.push(CallLink {
        from: edge.from,
        to: edge.to,
        call: edge.call.clone(),
        arguments: edge.arguments.clone(),
    });
    fixture::error(
        require(&source.commands, &source.programs, &source.links),
        "dispatch arm call",
    );
    source.links.pop().ok_or("duplicate missing")?;
    Ok(())
}

fn reject_foreign_call(source: &mut FamilyCdSource) -> Result<(), String> {
    let save = |link: &&mut CallLink| link.from == "primary" && link.to == "save";
    let call = &mut source
        .links
        .iter_mut()
        .find(save)
        .ok_or("save call missing")?
        .call;
    let original = std::mem::take(&mut call.file_sha256);
    fixture::error(
        require(&source.commands, &source.programs, &source.links),
        "dispatch arm call",
    );
    let call = &mut source
        .links
        .iter_mut()
        .find(save)
        .ok_or("save call missing")?
        .call;
    call.file_sha256 = original;
    Ok(())
}

fn reject_temporary_substitution(
    checked: &mut super::super::ValidatedFamilyCd,
) -> Result<(), String> {
    let chain = checked.file_current_chain_identity()?;
    checked.temporary_sites(&chain)?;
    let link = checked
        .evidence
        .links
        .iter_mut()
        .find(|link| link.from == "file_current" && link.to == "file_temporary")
        .ok_or("temporary workspace route missing")?;
    link.from = "file_result";
    assert!(checked.temporary_sites(&chain).is_err());
    Ok(())
}

fn reject_workspace_substitution(
    checked: &mut super::super::ValidatedFamilyCd,
) -> Result<(), String> {
    assert_eq!(checked.dispatch_sites()?.count(), 18);
    let mut picked = checked.workspace_sites.remove(0);
    assert!(checked.dispatch_sites().is_err());
    let other = checked
        .workspace_sites
        .first_mut()
        .ok_or("workspace outcome missing")?;
    std::mem::swap(&mut picked[1], &mut other[1]);
    checked.workspace_sites.insert(0, picked);
    assert!(checked.dispatch_sites().is_err());
    let [first, second, ..] = checked.workspace_sites.as_mut_slice() else {
        return Err("workspace control pair missing".into());
    };
    std::mem::swap(&mut first[1], &mut second[1]);
    assert_eq!(checked.dispatch_sites()?.count(), 18);
    Ok(())
}
