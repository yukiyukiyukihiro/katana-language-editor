use super::*;

pub(super) fn empty_facts() -> TypedFacts {
    TypedFacts {
        anchor: FactEvidence::Captured { facts: Vec::new() },
        enum_variant: FactEvidence::Captured { facts: Vec::new() },
        construction: FactEvidence::Captured { facts: Vec::new() },
        test_declaration: FactEvidence::Captured { facts: Vec::new() },
        external_definition: FactEvidence::NotCaptured {
            reason: String::new(),
        },
        search_routes: Vec::new(),
        replace_route_source_tree_sha256: None,
        dirty_status_source: Vec::new(),
        activity_status_source: Vec::new(),
        toc_scroll_source: Vec::new(),
        breadcrumb_source: Vec::new(),
        document_navigation_source: Vec::new(),
        command_dispatch_source_sha256: None,
        cursor_entry_source: Vec::new(),
        external_invocation: FactEvidence::NotCaptured {
            reason: String::new(),
        },
    }
}
