use super::CanonicalLeafBindingEvidence;
#[cfg(test)]
use super::semantic;
use crate::source_closure::source_reference_closure::ValidatedReferenceClosure;

impl CanonicalLeafBindingEvidence {
    #[cfg(test)]
    pub(crate) fn release_completeness_errors(&self) -> Vec<String> {
        let mut errors = self.source_completeness_errors();
        errors.extend(semantic::completeness_errors(&self.semantic_memberships));
        errors
    }

    #[cfg(test)]
    pub(super) fn source_completeness_errors(&self) -> Vec<String> {
        self.completeness(None)
    }

    pub(in crate::source_closure) fn source_completeness_with_reference(
        &self,
        reference: &ValidatedReferenceClosure,
    ) -> Result<Vec<String>, String> {
        reference.require_binding(self)?;
        reference.require_family()?;
        reference.require_branch_relations(self)?;
        Ok(self.completeness(Some(reference)))
    }

    /* WHY: 認証失敗は成功へ変換せず、欠落tokenと元の全不完全理由を同じErrへ残す。
     * 戻り値は診断文字列だけで、referenceやValidated結果を発行しない。
     */
    pub(in crate::source_closure) fn source_completeness_failure(&self, cause: String) -> String {
        let mut errors = self.completeness(None);
        errors.push(cause);
        errors.join("; ")
    }

    fn completeness(&self, reference: Option<&ValidatedReferenceClosure>) -> Vec<String> {
        let mut errors = Vec::new();
        self.append_capture_completeness_errors(&mut errors);
        match reference {
            Some(reference) => errors.extend(reference.residuals()),
            None if !self.t2.unresolved.is_empty()
                || !self.structured.requirement_unresolved.is_empty() =>
            {
                errors.push("canonical binding has unresolved or unbound T2 population".into());
            }
            None => {}
        }
        self.append_other_completeness_errors(&mut errors);
        errors
    }

    fn append_capture_completeness_errors(&self, errors: &mut Vec<String>) {
        if !self.branch_scopes.is_captured() {
            errors.push("canonical binding branch scopes were not captured".into());
        }
        if matches!(
            self.source_anchors,
            super::super::source_anchor_binding::SourceAnchorEvidence::NotCaptured { .. }
        ) {
            errors.push("canonical binding source anchors were not captured".into());
        }
        if self
            .inventory
            .rows
            .iter()
            .any(|row| !row.unresolved.is_empty())
        {
            errors.push("canonical binding has unresolved inventory rows".into());
        }
    }

    fn append_other_completeness_errors(&self, errors: &mut Vec<String>) {
        if !self.t2.unbound_branches.is_empty() {
            errors.push("canonical binding has unresolved or unbound T2 population".into());
        }
        if !self.t3.unresolved.is_empty() || !self.t3.unmatched_requirement_binding_ids.is_empty() {
            errors.push("canonical binding has unresolved or unmatched T3 population".into());
        }
        if !self.structured.unmatched_requirement_binding_ids.is_empty()
            || !self.structured.zero_reference_routes.is_empty()
            || !self.structured.unbound_branches.is_empty()
            || !self.structured.source_action_unresolved.is_empty()
        {
            errors.push("canonical binding has unresolved structured candidate population".into());
        }
    }
}
