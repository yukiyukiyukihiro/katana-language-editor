use super::SearchNavigationState;

pub(crate) struct ScrollContract;

impl ScrollContract {
    pub(crate) fn assert_independent_intents(
        actual: &SearchNavigationState,
        expected: &SearchNavigationState,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let actual_request = actual.pending().ok_or("actual request missing")?;
        let expected_request = expected.pending().ok_or("expected request missing")?;
        assert_eq!(actual_request.target, expected_request.target);
        assert_eq!(actual_request.alignment, expected_request.alignment);
        assert_ne!(actual_request.token, expected_request.token);
        assert_metadata(actual, expected);
        Ok(())
    }

    pub(crate) fn assert_retained_state(
        before: &SearchNavigationState,
        after: &SearchNavigationState,
    ) {
        let original_request = before.pending();
        assert_eq!(after.pending(), original_request);
        assert_metadata(before, after);
    }
}

fn assert_metadata(left: &SearchNavigationState, right: &SearchNavigationState) {
    assert_eq!(left.sequence, right.sequence);
    assert_eq!(left.source, right.source);
    assert_eq!(left.issued, right.issued);
    assert_eq!(left.content_revision, right.content_revision);
    assert_eq!(left.binding, right.binding);
    assert_eq!(left.terminal, right.terminal);
}
