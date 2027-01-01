use crate::test_support_frame_results as shared;

pub(super) fn finish<T>(results: Vec<Result<T, String>>, completed: usize) -> Result<T, String> {
    shared::finish(results, completed).map_err(|error| error.to_string())
}
