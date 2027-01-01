use super::{Inputs, SEARCH_GUARD_SOURCE_LINE, select};

pub(super) fn mutate_line(
    text: &str,
    line: usize,
    original: &str,
    changed: &str,
) -> Result<String, String> {
    let mut lines = text.split_inclusive('\n').collect::<Vec<_>>();
    let target = lines
        .get_mut(line - 1)
        .ok_or("source tamper line missing")?;
    if target.trim() != original {
        return Err(format!("unexpected source tamper original at line {line}"));
    }
    let replacement = target.replacen(original, changed, 1);
    *target = &replacement;
    let mutated = lines.concat();
    let changed_lines = text
        .lines()
        .zip(mutated.lines())
        .enumerate()
        .filter_map(|(index, (old, new))| (old != new).then_some(index + 1))
        .collect::<Vec<_>>();
    assert_eq!(changed_lines, [line]);
    if line == SEARCH_GUARD_SOURCE_LINE {
        assert_eq!(text.lines().nth(66).map(str::trim), Some(original));
        assert_eq!(text.lines().nth(66), mutated.lines().nth(66));
    }
    Ok(mutated)
}

pub(super) fn reject_source_bytes(
    input: &Inputs,
    sources: &[(String, String, String)],
) -> Result<(), String> {
    let borrowed = sources
        .iter()
        .map(|(p, h, t)| (p.as_str(), h.as_str(), t.as_str()))
        .collect::<Vec<_>>();
    let error = select(
        &input.source_leaf_candidates.candidates,
        &input.branch_catalog,
        &input.action_origins,
        &borrowed,
        input.core.as_bytes(),
    )
    .err()
    .ok_or("source tamper accepted")?;
    assert!(
        error.contains("reviewed source identity differs"),
        "{error}"
    );
    Ok(())
}
