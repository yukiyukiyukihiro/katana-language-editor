use super::{DocumentSnapshot, FunctionalEditorHost};

pub(in super::super) fn snapshot(host: &FunctionalEditorHost) -> Result<DocumentSnapshot, String> {
    let actual = host.state();
    DocumentSnapshot::new(
        actual.text,
        actual.selection,
        actual.revision,
        actual.read_only,
    )
    .map_err(|error| format!("actual host snapshot: {error:?}"))
}
