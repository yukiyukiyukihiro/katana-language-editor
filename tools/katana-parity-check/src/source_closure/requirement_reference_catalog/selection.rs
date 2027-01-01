use super::model::{Candidate, FileIdentity, Occurrence, SelectionOutcome, SemanticUnresolved};
use super::reference_selector::ReferenceSelector;

pub(super) fn select(
    occurrence: &mut Occurrence,
    path: &str,
    source_sha256: &str,
    candidates: &[Candidate],
) {
    occurrence.candidates.clear();
    occurrence.unresolved.clear();
    occurrence.file = Some(FileIdentity {
        path: path.into(),
        sha256: source_sha256.into(),
    });
    if select_reference(occurrence, path, source_sha256, candidates) {
        append_candidate_unresolved(occurrence);
    }
}

fn select_reference(
    occurrence: &mut Occurrence,
    path: &str,
    source_sha256: &str,
    candidates: &[Candidate],
) -> bool {
    let Some(selector) = ReferenceSelector::parse(occurrence) else {
        occurrence.selection = SelectionOutcome::Unsupported;
        occurrence
            .unresolved
            .push(SemanticUnresolved::UnsupportedSyntax);
        return false;
    };
    let Some(target) = selector.symbol() else {
        occurrence.selection = SelectionOutcome::FileOnly;
        occurrence
            .unresolved
            .extend([SemanticUnresolved::ExecutionEffect]);
        return false;
    };
    occurrence.candidates = matching_candidates(target, path, source_sha256, candidates);
    classify_candidates(occurrence);
    true
}

pub(super) fn select_row_symbol(
    occurrence: &mut Occurrence,
    file: &FileIdentity,
    candidates: &[Candidate],
) {
    occurrence.candidates =
        matching_candidates(&occurrence.content, &file.path, &file.sha256, candidates);
    occurrence.file = Some(file.clone());
    occurrence.unresolved.clear();
    classify_candidates(occurrence);
    append_candidate_unresolved(occurrence);
}

fn matching_candidates(
    target: &str,
    path: &str,
    source_sha256: &str,
    candidates: &[Candidate],
) -> Vec<Candidate> {
    let mut parts = target.split("::").map(str::to_string).collect::<Vec<_>>();
    let method = parts.pop().unwrap_or_default();
    candidates
        .iter()
        .filter(|candidate| {
            candidate.path == path
                && candidate.name == method
                && candidate.file_sha256 == source_sha256
                && candidate.owner_paths.contains(&parts)
        })
        .cloned()
        .collect()
}

fn classify_candidates(occurrence: &mut Occurrence) {
    match occurrence.candidates.len() {
        0 => {
            occurrence.selection = SelectionOutcome::NoCandidate;
            occurrence
                .unresolved
                .push(SemanticUnresolved::NoDeclaration);
        }
        1 => {
            occurrence.selection = SelectionOutcome::UniqueSyntacticCandidate;
            occurrence.unresolved.extend([
                SemanticUnresolved::TypeAlias,
                SemanticUnresolved::Import,
                SemanticUnresolved::Dispatch,
                SemanticUnresolved::ControlFlow,
                SemanticUnresolved::MacroExpansion,
                SemanticUnresolved::ExecutionEffect,
            ]);
        }
        _ => {
            occurrence.selection = SelectionOutcome::MultipleCandidates;
            occurrence
                .unresolved
                .push(SemanticUnresolved::MultipleDeclarations);
        }
    }
}

fn append_candidate_unresolved(occurrence: &mut Occurrence) {
    for candidate in &occurrence.candidates {
        for reason in &candidate.unresolved {
            if !occurrence.unresolved.contains(reason) {
                occurrence.unresolved.push(reason.clone());
            }
        }
    }
}
