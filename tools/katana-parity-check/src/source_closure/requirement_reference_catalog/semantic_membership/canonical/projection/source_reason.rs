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
        _ => true,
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
