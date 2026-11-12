use super::super::requirement_binding::RequirementBinding;
use super::types::SourceActionFact;

pub(super) struct ActionSite {
    pub(super) path: &'static str,
    pub(super) sha256: &'static str,
    pub(super) span: &'static str,
}

impl ActionSite {
    pub(super) fn matches(&self, fact: &SourceActionFact) -> bool {
        fact.path == self.path && fact.sha256 == self.sha256 && fact.span == self.span
    }
}

pub(super) type HandlerBranch = (&'static str, (usize, usize), &'static str);

pub(super) struct HandlerBranches {
    pub(super) requirement: &'static str,
    pub(super) path: &'static str,
    pub(super) sha256: &'static str,
    pub(super) branches: &'static [HandlerBranch],
}

impl HandlerBranches {
    pub(super) fn matches(&self, binding: &RequirementBinding) -> bool {
        binding.requirement_id == self.requirement
            && binding.short_reference == self.path
            && binding.source_path == self.path
            && binding.source_sha256 == self.sha256
            && self.branches.iter().any(|&(id, lines, excerpt)| {
                binding.branch_id == id
                    && (binding.span_start_line, binding.span_end_line) == lines
                    && binding.source_excerpt_sha256 == excerpt
            })
    }
}
