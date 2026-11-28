use super::*;

const PLANNED_UNGROUP: (&str, usize, usize, &str) = (DECISION, 95, 101, "sha256:file");

fn ungroup_binding() -> FunctionalSourceBinding {
    let (path, start_line, end_line, hash) = PLANNED_UNGROUP;
    FunctionalSourceBinding {
        schema: SCHEMA.into(),
        case: UNGROUP_CASE.into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        source: vec![super::super::SourceAnchor {
            path: path.into(),
            start_line,
            end_line,
            source_sha256: hash.into(),
            excerpt_sha256: "sha256:excerpt".into(),
        }],
        artifacts: Default::default(),
    }
}

fn matches_ungroup(
    binding: &FunctionalSourceBinding,
    planned: (&str, usize, usize, &str),
) -> Result<bool, String> {
    let bytes = serde_json::to_vec(binding).map_err(|error| error.to_string())?;
    matches_tab_ungroup_binding(&bytes, planned)
}

#[test]
fn ungroup_binding_matches_exact_decision() -> Result<(), String> {
    assert!(matches_ungroup(&ungroup_binding(), PLANNED_UNGROUP)?);
    Ok(())
}

#[test]
fn ungroup_binding_rejects_transfer_case() -> Result<(), String> {
    let mut binding = ungroup_binding();
    binding.case = TRANSFER_CASE.into();
    assert!(!matches_ungroup(&binding, PLANNED_UNGROUP)?);
    Ok(())
}

#[test]
fn ungroup_binding_rejects_wrong_decision_span() -> Result<(), String> {
    let mut binding = ungroup_binding();
    binding.source[0].start_line = 90;
    binding.source[0].end_line = 94;
    assert!(!matches_ungroup(&binding, PLANNED_UNGROUP)?);
    assert!(!matches_ungroup(
        &binding,
        (DECISION, 90, 94, "sha256:file")
    )?);
    Ok(())
}

#[test]
fn ungroup_binding_rejects_wrong_decision_hash() -> Result<(), String> {
    let mut binding = ungroup_binding();
    binding.source[0].source_sha256 = "sha256:other".into();
    assert!(!matches_ungroup(&binding, PLANNED_UNGROUP)?);
    Ok(())
}

#[test]
fn ungroup_binding_rejects_duplicate_decision() -> Result<(), String> {
    let mut binding = ungroup_binding();
    binding.source.extend(ungroup_binding().source);
    assert!(!matches_ungroup(&binding, PLANNED_UNGROUP)?);
    Ok(())
}
