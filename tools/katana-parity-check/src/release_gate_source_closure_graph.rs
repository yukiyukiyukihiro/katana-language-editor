use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::{
    KLE_HOST_EFFECT_WORKFLOW, SOURCE_CLOSURE_CONSUMER_WORKFLOW, SOURCE_CLOSURE_GENERATION_WORKFLOW,
};

#[derive(Clone, Copy)]
pub(crate) enum SourceClosureWorkflowDocument {
    Generation,
    Consumer,
    HostEffect,
}

pub(crate) struct SourceClosureWorkflowGraph<'a> {
    generation: &'a str,
    consumer: &'a str,
    host_effect: &'a str,
}

impl SourceClosureWorkflowGraph<'static> {
    pub(crate) fn active() -> Self {
        Self::new(
            SOURCE_CLOSURE_GENERATION_WORKFLOW.as_str(),
            SOURCE_CLOSURE_CONSUMER_WORKFLOW.as_str(),
            KLE_HOST_EFFECT_WORKFLOW,
        )
    }
}

impl<'a> SourceClosureWorkflowGraph<'a> {
    pub(crate) fn new(generation: &'a str, consumer: &'a str, host_effect: &'a str) -> Self {
        Self {
            generation,
            consumer,
            host_effect,
        }
    }

    pub(crate) fn lines(&self, document: SourceClosureWorkflowDocument) -> Vec<&'a str> {
        self.source(document).lines().collect()
    }

    pub(crate) fn job(
        &self,
        document: SourceClosureWorkflowDocument,
        job: &str,
    ) -> Result<Vec<&'a str>, String> {
        let lines = self.lines(document);
        Ok(ReleaseGateAudit::job_section(&lines, job)?.to_vec())
    }

    fn source(&self, document: SourceClosureWorkflowDocument) -> &'a str {
        match document {
            SourceClosureWorkflowDocument::Generation => self.generation,
            SourceClosureWorkflowDocument::Consumer => self.consumer,
            SourceClosureWorkflowDocument::HostEffect => self.host_effect,
        }
    }
}
