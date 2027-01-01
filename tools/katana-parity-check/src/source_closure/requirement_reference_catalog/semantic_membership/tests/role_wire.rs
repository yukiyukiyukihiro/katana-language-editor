use super::super::model::Role;

const CASES: [(Role, &str, &str); 12] = [
    (Role::File, "file_membership", "FileMembership"),
    (
        Role::SearchActionRoute,
        "search_action_route_membership",
        "SearchActionRouteMembership",
    ),
    (
        Role::SourceLineRange,
        "source_line_range_membership",
        "SourceLineRangeMembership",
    ),
    (
        Role::Signature,
        "signature_membership",
        "SignatureMembership",
    ),
    (
        Role::Implementation,
        "implementation_membership",
        "ImplementationMembership",
    ),
    (
        Role::FreeFunction,
        "free_function_membership",
        "FreeFunctionMembership",
    ),
    (
        Role::EnumVariant,
        "enum_variant_membership",
        "EnumVariantMembership",
    ),
    (
        Role::DataConstruction,
        "data_construction_membership",
        "DataConstructionMembership",
    ),
    (
        Role::StructDeclaration,
        "struct_declaration_membership",
        "StructDeclarationMembership",
    ),
    (
        Role::TestDeclaration,
        "test_declaration_membership",
        "TestDeclarationMembership",
    ),
    (
        Role::ExternalDefinition,
        "external_definition_membership",
        "ExternalDefinitionMembership",
    ),
    (
        Role::ExternalInvocation,
        "external_invocation_membership",
        "ExternalInvocationMembership",
    ),
];

#[test]
fn all_roles_roundtrip_with_exact_legacy_wire_names() -> Result<(), serde_json::Error> {
    for (role, wire, _) in CASES {
        let encoded = serde_json::to_value(role)?;
        assert_eq!(encoded, serde_json::json!(wire));
        assert_eq!(serde_json::from_value::<Role>(encoded)?, role);
    }
    Ok(())
}

#[test]
fn roles_reject_legacy_rust_names_and_shortened_wire_names() {
    for (_, wire, old_variant) in CASES {
        for invalid in [old_variant, wire.trim_end_matches("_membership")] {
            assert!(
                serde_json::from_value::<Role>(serde_json::json!(invalid)).is_err(),
                "unexpected role alias: {invalid}"
            );
        }
    }
}
