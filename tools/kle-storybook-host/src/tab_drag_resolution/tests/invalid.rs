#![cfg(test)]

use super::{Error, paths, resolve};

#[test]
fn out_of_range_source_is_rejected() {
    assert_eq!(
        resolve(&paths(&["a"]), &[], &[0], 1, 0, false),
        Err(Error::InvalidSource {
            index: 1,
            documents_len: 1
        })
    );
}

#[test]
fn out_of_range_visible_index_is_rejected() {
    assert_eq!(
        resolve(&paths(&["a"]), &[], &[0, 9], 0, 0, false),
        Err(Error::InvalidVisibleIndex {
            position: 1,
            index: 9,
            documents_len: 1
        })
    );
}

#[test]
fn boundary_is_not_clamped_to_the_strip_end() {
    assert_eq!(
        resolve(&paths(&["a"]), &[], &[0], 0, 2, false),
        Err(Error::InvalidBoundary {
            boundary: 2,
            visible_len: 1
        })
    );
}

#[test]
fn invisible_source_is_not_substituted_with_another_document() {
    assert_eq!(
        resolve(&paths(&["a", "b"]), &[], &[1], 0, 0, false),
        Err(Error::InvisibleSource { index: 0 })
    );
}
