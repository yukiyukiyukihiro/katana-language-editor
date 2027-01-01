#![cfg(test)]

use super::*;
mod fixture;
mod mutations;
mod routes;

#[test]
fn genuine_checked_view_rejects_missing_call_directly() -> Result<(), String> {
    fixture::with_positive(|checked, cases| {
        fixture::baseline(checked, cases)?;
        let (from, to) = CHAIN.first().ok_or("empty reviewed chain")?;
        let before = checked.evidence.links.len();
        assert_eq!(
            checked
                .evidence
                .links
                .iter()
                .filter(|link| link.from == *from && link.to == *to)
                .count(),
            1
        );
        checked
            .evidence
            .links
            .retain(|link| link.from != *from || link.to != *to);
        assert_eq!(before.checked_sub(1), Some(checked.evidence.links.len()));
        fixture::error(
            index::FileCurrentView::new(checked),
            "FileCurrent call chain",
        );
        Ok(())
    })
}

#[test]
fn genuine_checked_view_rejects_missing_byte_view_directly() -> Result<(), String> {
    fixture::with_positive(|checked, cases| {
        fixture::baseline(checked, cases)?;
        let case = fixture::then_case(cases)?;
        let view = index::FileCurrentView::new(checked)?;
        assert!(
            view.identity(&case.branch, &case.edge, Some(&case.bytes), &case.source)?
                .is_some()
        );
        fixture::error(
            view.identity(&case.branch, &case.edge, None, &case.source),
            "original AST byte site missing",
        );
        Ok(())
    })
}

#[test]
fn genuine_checked_view_rejects_foreign_node_directly() -> Result<(), String> {
    fixture::with_positive(|checked, cases| {
        fixture::baseline(checked, cases)?;
        let case = fixture::then_case(cases)?;
        let bytes = mutations::foreign_bytes(checked)?;
        assert_ne!(bytes, case.bytes);
        let view = index::FileCurrentView::new(checked)?;
        fixture::error(
            view.identity(&case.branch, &case.edge, Some(&bytes), &case.source),
            "branch node missing",
        );
        Ok(())
    })
}

#[test]
fn genuine_checked_view_rejects_foreign_guard_directly() -> Result<(), String> {
    fixture::with_positive(|checked, cases| {
        fixture::baseline(checked, cases)?;
        let case = fixture::then_case(cases)?;
        mutations::foreign_guard(checked, case)?;
        let view = index::FileCurrentView::new(checked)?;
        fixture::error(
            view.identity(&case.branch, &case.edge, Some(&case.bytes), &case.source),
            "guard is outside the reviewed outcomes",
        );
        Ok(())
    })
}
