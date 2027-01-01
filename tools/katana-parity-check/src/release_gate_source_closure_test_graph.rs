use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_graph::SourceClosureWorkflowGraph;
use crate::release_gate_sources::{
    KLE_HOST_EFFECT_WORKFLOW, SOURCE_CLOSURE_CONSUMER_WORKFLOW, SOURCE_CLOSURE_GENERATION_WORKFLOW,
};

pub(crate) enum WorkflowFixtureDocument {
    Generation,
    Consumer,
    HostEffect,
}

pub(crate) struct WorkflowGraphFixture {
    generation: String,
    consumer: String,
    host_effect: String,
}

impl WorkflowGraphFixture {
    pub(crate) fn active() -> Self {
        Self {
            generation: SOURCE_CLOSURE_GENERATION_WORKFLOW.to_owned(),
            consumer: SOURCE_CLOSURE_CONSUMER_WORKFLOW.to_owned(),
            host_effect: KLE_HOST_EFFECT_WORKFLOW.to_owned(),
        }
    }

    pub(crate) fn graph(&self) -> SourceClosureWorkflowGraph<'_> {
        SourceClosureWorkflowGraph::new(&self.generation, &self.consumer, &self.host_effect)
    }

    pub(crate) fn assert_valid(&self) -> Result<(), String> {
        ReleaseGateAudit::validate_source_closure_workflow_graph(&self.graph())
    }

    pub(crate) fn document(&self, document: WorkflowFixtureDocument) -> &str {
        match document {
            WorkflowFixtureDocument::Generation => &self.generation,
            WorkflowFixtureDocument::Consumer => &self.consumer,
            WorkflowFixtureDocument::HostEffect => &self.host_effect,
        }
    }

    pub(crate) fn replace_expected(
        &mut self,
        document: WorkflowFixtureDocument,
        needle: &str,
        replacement: &str,
        expected_count: usize,
    ) -> Result<(), String> {
        let source = self.document_mut(document);
        let actual_count = source.matches(needle).count();
        if actual_count != expected_count {
            return Err(format!(
                "workflow mutation expected {expected_count} occurrences of `{needle}`, found {actual_count}"
            ));
        }
        let mutated = source.replace(needle, replacement);
        if mutated == *source {
            return Err(format!("workflow mutation did not change `{needle}`"));
        }
        *source = mutated;
        Ok(())
    }

    pub(crate) fn replace_last_expected(
        &mut self,
        document: WorkflowFixtureDocument,
        needle: &str,
        replacement: &str,
        expected_count: usize,
    ) -> Result<(), String> {
        let source = self.document_mut(document);
        let actual_count = source.matches(needle).count();
        if actual_count != expected_count {
            return Err(format!(
                "workflow mutation expected {expected_count} occurrences of `{needle}`, found {actual_count}"
            ));
        }
        if needle == replacement {
            return Err(format!("workflow mutation does not change `{needle}`"));
        }
        let start = source
            .rfind(needle)
            .ok_or_else(|| format!("workflow mutation target is missing `{needle}`"))?;
        source.replace_range(start..start + needle.len(), replacement);
        Ok(())
    }

    fn document_mut(&mut self, document: WorkflowFixtureDocument) -> &mut String {
        match document {
            WorkflowFixtureDocument::Generation => &mut self.generation,
            WorkflowFixtureDocument::Consumer => &mut self.consumer,
            WorkflowFixtureDocument::HostEffect => &mut self.host_effect,
        }
    }
}
