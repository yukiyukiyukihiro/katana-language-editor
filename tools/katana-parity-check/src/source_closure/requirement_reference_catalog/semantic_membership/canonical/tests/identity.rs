use super::*;

#[test]
fn ordered_full_identity_rejects_candidate_row_occurrence_owner_and_span_drift()
-> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    f.validated(&context)?;
    let original =
        serde_json::to_value(&f.binding.semantic_memberships).map_err(|e| e.to_string())?;
    for path in [
        "/captured/catalog/references/rows/0/raw_row",
        "/captured/catalog/references/rows/0/occurrences/0/raw",
        "/captured/catalog/typed_facts/anchor/captured/facts/0/anchor/syntax/raw",
    ] {
        let mut changed = original.clone();
        let value = changed
            .pointer_mut(path)
            .ok_or_else(|| format!("real capture mutation path missing: {path}"))?;
        *value = serde_json::json!("changed");
        let evidence: CanonicalMembershipEvidence =
            serde_json::from_value(changed).map_err(|e| e.to_string())?;
        assert!(
            validate_embedded(&f.current(), &evidence, &context).is_err(),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn same_body_different_full_ancestors_and_impl_context_are_distinct() -> Result<(), String> {
    let a = "mod a { trait X { fn f(&self); } impl<T> X for T where T: Copy { fn f(&self) {} } }";
    let b = "mod b { trait X { fn f(&self); } impl<T> X for T where T: Clone { fn f(&self) {} } }";
    let x = crate::source_closure::source_anchor::typed_context::collect(a)?;
    let y = crate::source_closure::source_anchor::typed_context::collect(b)?;
    assert_ne!(
        super::super::identity::hash(&x)?,
        super::super::identity::hash(&y)?
    );
    assert!(x.iter().any(|f| {
        f.impl_context
            .as_ref()
            .is_some_and(|c| c.generics.is_some() && c.where_clause.is_some())
    }));
    Ok(())
}
