use super::super::{continuations, dispatch, handlers, links, source::VerifiedPrograms};
use super::support::bundle;

#[test]
fn six_registered_commands_bind_exact_dispatch_with_two_secondary_fallbacks() -> Result<(), String>
{
    let bundle = bundle()?;
    let sources = VerifiedPrograms::new(&bundle)?;
    let programs = handlers::derive(&sources)?;
    let (commands, sites) = dispatch::derive(&sources, &programs)?;
    assert_eq!(sites.len(), commands.len());
    assert_eq!(commands.len(), 6);
    assert_eq!(
        commands
            .iter()
            .filter(|command| command.fallback.is_some())
            .count(),
        2
    );
    let ids = commands
        .iter()
        .map(|command| command.registration.id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ids, super::super::legacy::registration::FILE_IDS);
    for command in commands {
        assert!(!command.program_ids.is_empty());
        assert_eq!(command.registration.fields.len(), 7);
        assert!(command.pattern.bytes.start >= command.dispatch.bytes.start);
        assert!(command.pattern.bytes.end <= command.dispatch.bytes.end);
    }
    Ok(())
}

#[test]
fn every_handler_omission_or_duplicate_prevents_complete_cd_graph() -> Result<(), String> {
    let bundle = bundle()?;
    let sources = VerifiedPrograms::new(&bundle)?;
    let programs = handlers::derive(&sources)?;
    dispatch::derive(&sources, &programs)?;
    let calls = links::derive(&programs)?;
    continuations::derive(&programs, &calls)?;
    for index in 0..programs.len() {
        let mut missing = programs.clone();
        missing.remove(index);
        assert!(
            dispatch::derive(&sources, &missing).is_err()
                || links::derive(&missing).is_err()
                || continuations::derive(&missing, &calls).is_err()
        );
        let mut duplicate = programs.clone();
        duplicate.push(programs[index].clone());
        assert!(
            dispatch::derive(&sources, &duplicate).is_err()
                || links::derive(&duplicate).is_err()
                || continuations::derive(&duplicate, &calls).is_err()
        );
    }
    Ok(())
}
