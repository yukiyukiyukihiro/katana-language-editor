use crate::{WorkspaceGlobalOperation, global_operation::GlobalOperationRequest};
use std::path::Path;

#[test]
fn find_excludes_the_three_documented_virtual_prefixes() {
    for excluded in [
        "Katana://Welcome",
        "Katana://Guide",
        "Katana://ChangeLog",
        "Katana://WelcomeExtra",
    ] {
        assert_excluded(excluded);
    }
    for other in ["Katana://Other", "katana://Welcome"] {
        assert_included(other);
    }
}

fn assert_excluded(path: &str) {
    assert!(request(path).is_none(), "expected exclusion for {path}");
    let child = format!("{path}/chapter");
    assert!(
        request(&child).is_none(),
        "expected prefix exclusion for {child}"
    );
}

fn assert_included(path: &str) {
    assert!(
        request(path).is_some(),
        "unexpected Find exclusion for {path}"
    );
}

fn request(path: &str) -> Option<GlobalOperationRequest> {
    GlobalOperationRequest::for_document(WorkspaceGlobalOperation::ToggleDocSearch, Path::new(path))
}
