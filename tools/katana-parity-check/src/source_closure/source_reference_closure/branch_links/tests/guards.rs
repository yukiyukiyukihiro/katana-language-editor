use super::super::Qualification;
use super::{assertions, fixture};
use std::collections::BTreeSet;

pub(super) fn check(case: &fixture::Case<'_>) -> Result<(), String> {
    let links = &case.reference.branch_links;
    let mut guards = Vec::new();
    let mut proofs = BTreeSet::new();
    for row in &links.rows {
        let input = &links.inputs[row.ordinal];
        if input.raw.kind != "cfg" {
            continue;
        }
        if input.raw.condition != "test" {
            assert!(!matches!(
                row.qualification,
                Qualification::TestSourceSupportOpen { .. }
            ));
            continue;
        }
        assert_eq!(input.edge.to_symbol.as_deref(), Some("test"));
        assert_eq!(input.edge.from_file, input.raw.file);
        assert_eq!(input.edge.from_symbol, row.owner);
        assert_eq!(input.edge.span, row.span);
        assert_eq!(
            input.raw.incoming_edges.as_slice(),
            std::slice::from_ref(&input.edge.id)
        );
        assert_eq!(row.occurrence_identity, None);
        let Qualification::TestSourceSupportOpen { proof } = &row.qualification else {
            return Err("test guard was not separately classified".into());
        };
        assert!(proofs.insert(proof));
        guards.push(row.ordinal);
    }
    assert_eq!(guards.len(), fixture::CFG_GUARDS);
    let loop_site = fixture::support(case)?;
    let bodies = links
        .rows
        .iter()
        .filter(|row| {
            row.kind == "for_body"
                && row.owner == links.rows[loop_site].owner
                && links.inputs[row.ordinal].raw.file == super::super::test_support::PATH
        })
        .collect::<Vec<_>>();
    let [body] = bodies.as_slice() else {
        return Err("expected one extension loop body".into());
    };
    let Qualification::TestSourceSupportOpen { proof } = &body.qualification else {
        return Err("missing extension loop body proof".into());
    };
    assert!(proofs.insert(proof));
    assert_eq!(body.occurrence_identity, None);
    assertions::claims(case, 1, "role differs", |rows| {
        rows[body.ordinal].qualification = rows[loop_site].qualification.clone();
        Ok(1)
    })?;
    for target in [guards[1], loop_site, fixture::execution(case)?] {
        assertions::claims(case, 1, "role differs", |rows| {
            rows[target].qualification = rows[guards[0]].qualification.clone();
            Ok(1)
        })?;
    }
    Ok(())
}
