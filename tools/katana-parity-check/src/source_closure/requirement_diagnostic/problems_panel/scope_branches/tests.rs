use super::{ACTIVE, GUARD, OPEN, Pin, SCOPE, WRITE, capture};
use crate::source_closure::model::{BranchRecord, TextSpan};

#[test]
fn preserves_distinct_guard_write_and_scope_choices() -> Result<(), String> {
    let proof = capture(&rows())?;
    assert_eq!(proof.changed_guard.branch_id, GUARD.id);
    assert_eq!(proof.scope_write.branch_id, WRITE.id);
    assert_eq!(proof.active_tab.branch_id, ACTIVE.id);
    assert_eq!(proof.open_tabs.branch_id, OPEN.id);
    Ok(())
}

#[test]
fn rejects_swapped_identity_or_tampered_excerpt() {
    let mut swapped = rows();
    swapped[2].branch_id = OPEN.id.to_owned();
    swapped[3].branch_id = ACTIVE.id.to_owned();
    assert!(capture(&swapped).is_err());

    let mut changed = rows();
    changed[1].source_excerpt_sha256 = ACTIVE.excerpt.to_owned();
    assert!(capture(&changed).is_err());

    let mut changed_body = rows();
    changed_body[2].condition = changed_body[3].condition.clone();
    assert!(capture(&changed_body).is_err());
}

#[test]
fn rejects_missing_guard_or_ambiguous_choice() {
    assert!(capture(&rows()[1..]).is_err());
    let mut duplicate = rows();
    duplicate.push(row(
        &OPEN,
        "{\n            ProblemsScope::OpenTabs\n        }",
    ));
    assert!(capture(&duplicate).is_err());
}

fn rows() -> Vec<BranchRecord> {
    vec![
        row(&GUARD, "response.changed()"),
        row(
            &WRITE,
            "{\n            state.diagnostics.scope = Self::scope_from_label(&selected, &active_tab_label);\n        }",
        ),
        row(
            &ACTIVE,
            "{\n            ProblemsScope::ActiveTab\n        }",
        ),
        row(&OPEN, "{\n            ProblemsScope::OpenTabs\n        }"),
    ]
}

fn row(pin: &Pin, condition: &str) -> BranchRecord {
    BranchRecord {
        branch_id: pin.id.to_owned(),
        file: SCOPE.to_owned(),
        symbol: pin.symbol.to_owned(),
        kind: pin.kind.to_owned(),
        span: TextSpan {
            start_line: pin.start,
            end_line: pin.end,
        },
        condition: condition.to_owned(),
        active_profile_ids: Vec::new(),
        inactive_profile_predicates: Vec::new(),
        outcomes: Vec::new(),
        incoming_edges: Vec::new(),
        source_excerpt_sha256: pin.excerpt.to_owned(),
    }
}
