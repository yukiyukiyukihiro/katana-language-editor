use super::super::super::{declarations, model::DeclarationKind};

#[test]
fn named_struct_declaration_maps_to_its_distinct_source_only_role() -> Result<(), String> {
    let source = "pub struct Workspace { value: bool }\n";
    let hash = crate::source_closure::fingerprint::sha256_hex(source.as_bytes());
    let candidates = declarations::collect("file.rs", source, &hash)?;
    let candidate = candidates
        .iter()
        .find(|candidate| candidate.name == "Workspace")
        .ok_or("Workspace struct declaration missing")?;
    assert_eq!(candidate.kind, DeclarationKind::StructDeclaration);
    assert_eq!(
        super::super::identity::role(candidate),
        super::super::model::Role::StructDeclaration
    );
    Ok(())
}
use super::super::{identity, model::Role};

#[test]
fn full_identity_distinguishes_owner_trait_generic_where_negative_and_file() -> Result<(), String> {
    let sources = [
        "mod a { struct X; impl X { fn same() {} } }",
        "mod b { struct X; impl X { fn same() {} } }",
        "struct X; impl A for X { fn same() {} }",
        "struct X; impl B for X { fn same() {} }",
        "struct X<T>(T); impl<T> X<T> { fn same() {} }",
        "struct X<T>(T); impl<T> X<T> where T: Copy { fn same() {} }",
        "struct X; impl !A for X { fn same() {} }",
    ];
    let mut identities = std::collections::BTreeSet::new();
    for text in sources {
        let candidates = declarations::collect(
            "file.rs",
            text,
            &crate::source_closure::fingerprint::sha256_hex(text.as_bytes()),
        )?;
        let candidate = candidates
            .iter()
            .find(|candidate| candidate.name == "same")
            .ok_or("missing identity method candidate")?;
        assert_eq!(candidate.kind, DeclarationKind::ImplMethod);
        assert_eq!(identity::role(candidate), Role::Implementation);
        assert!(identities.insert(identity::digest(
            "kle.stage-a.local-full-identity.v1",
            candidate
        )?));
        let mut other_file = candidate.clone();
        other_file.path = "other.rs".into();
        assert_ne!(
            identity::digest("kle.stage-a.local-full-identity.v1", candidate)?,
            identity::digest("kle.stage-a.local-full-identity.v1", &other_file)?
        );
    }
    let text = "trait X { fn same(); } fn same() {}";
    let candidates = declarations::collect(
        "file.rs",
        text,
        &crate::source_closure::fingerprint::sha256_hex(text.as_bytes()),
    )?;
    assert_eq!(identity::role(&candidates[0]), Role::Signature);
    assert_eq!(identity::role(&candidates[1]), Role::FreeFunction);
    Ok(())
}
