use super::{
    Occurrence, ReferenceForm, ReferenceKind, Role, SelectionOutcome, SemanticUnresolved, Target,
};

const REGISTRY: &str = "fixed_katana_registry_dependency";
const WORKSPACE: &str = "fixed_katana_workspace";

pub(super) fn has_open_source_reason(
    occurrence: &Occurrence,
    bound: bool,
    targets: &[Target],
) -> bool {
    match occurrence.unresolved.as_slice() {
        [] => false,
        _ if !bound || targets.is_empty() => true,
        /* WHY: 照合済みソースの実行効果は、別の実行証跡判定で必須にする。 */
        [SemanticUnresolved::ExecutionEffect] => false,
        [reason] if occurrence.form == ReferenceForm::CodeSpan => {
            !covered_by_typed_source(occurrence, reason, targets)
        }
        [
            SemanticUnresolved::ControlFlow,
            SemanticUnresolved::ExecutionEffect,
        ] => !covered_by_search_route(occurrence, targets),
        _ => !covered_by_declaration(occurrence, targets),
    }
}

fn covered_by_typed_source(
    occurrence: &Occurrence,
    reason: &SemanticUnresolved,
    targets: &[Target],
) -> bool {
    let has_definition = has_typed_target(targets, Role::ExternalDefinition, REGISTRY);
    match (reason, &occurrence.kind, &occurrence.selection) {
        (
            SemanticUnresolved::NoDeclaration,
            ReferenceKind::FileAndSymbol,
            SelectionOutcome::NoCandidate,
        ) => {
            occurrence.file.is_some()
                && occurrence.candidates.is_empty()
                && has_definition
                && has_typed_target(targets, Role::ExternalInvocation, WORKSPACE)
        }
        (
            SemanticUnresolved::ExternalMeaning,
            ReferenceKind::Symbol,
            SelectionOutcome::Unsupported,
        ) => occurrence.file.is_none() && has_definition,
        (
            SemanticUnresolved::UnsupportedSyntax,
            ReferenceKind::Unknown,
            SelectionOutcome::Unsupported,
        ) => has_typed_target(targets, Role::DataConstruction, REGISTRY),
        _ => false,
    }
}

fn has_typed_target(targets: &[Target], expected: Role, origin: &str) -> bool {
    targets.iter().any(|target| {
        matches!(target, Target::Typed { role, identity, .. }
            if *role == expected && identity.origin == origin)
    })
}

fn covered_by_search_route(occurrence: &Occurrence, targets: &[Target]) -> bool {
    if occurrence.kind != ReferenceKind::FileLineRange
        || occurrence.selection != SelectionOutcome::FileLineRange
    {
        return false;
    }
    targets.iter().any(|target| {
        matches!(
            target,
            Target::LineRange {
                role: Role::SourceLineRange,
                ..
            }
        )
    }) && targets.iter().any(|target| {
        matches!(
            target,
            Target::SearchActionRoute {
                role: Role::SearchActionRoute,
                ..
            }
        )
    })
}

fn covered_by_declaration(occurrence: &Occurrence, targets: &[Target]) -> bool {
    use SemanticUnresolved::{
        ControlFlow, Dispatch, ExecutionEffect, Import, MacroExpansion, TypeAlias,
    };

    /* WHY: 固定宣言の参照に、実装経路を解析していないという汎用の診断を重ねない。 */
    occurrence.kind == ReferenceKind::FileAndSymbol
        && occurrence.selection == SelectionOutcome::UniqueSyntacticCandidate
        && occurrence.unresolved.as_slice()
            == [
                TypeAlias,
                Import,
                Dispatch,
                ControlFlow,
                MacroExpansion,
                ExecutionEffect,
            ]
        && matches!(
            targets,
            [Target::Local {
                role: Role::EnumVariant | Role::StructDeclaration | Role::TestDeclaration,
                ..
            }]
        )
}
