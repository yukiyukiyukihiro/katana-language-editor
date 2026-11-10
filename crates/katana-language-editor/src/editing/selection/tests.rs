use super::super::{ByteSelection, EditingError};

#[test]
fn maps_fixed_character_index_examples() -> Result<(), EditingError> {
    let cases = [
        ("", "", (0, 0), (0, 0)),
        ("", "日本", (0, 0), (0, 0)),
        ("ab", "abcd", (2, 2), (2, 2)),
        ("日A", "A日", (3, 4), (1, 4)),
        ("日A", "A日", (4, 3), (4, 1)),
        ("⭐️X", "A⭐️X", (3, 6), (1, 4)),
        ("👩‍💻X", "A👩‍💻X", (4, 7), (1, 5)),
        ("A\r\nB", "日\r\nB", (2, 3), (4, 5)),
        ("abcd", "日", (4, 2), (3, 3)),
        ("日", "", (3, 0), (0, 0)),
    ];

    for (before, after, (anchor, focus), (expected_anchor, expected_focus)) in cases {
        assert_eq!(
            ByteSelection::new(anchor, focus).preserve_character_indices(before, after)?,
            ByteSelection::new(expected_anchor, expected_focus),
            "before={before:?}, after={after:?}"
        );
    }
    Ok(())
}

#[test]
fn preserves_all_valid_boundary_pairs_for_identical_text() -> Result<(), EditingError> {
    let text = "A⭐️\r\n日";
    let boundaries = [0, 1, 4, 7, 8, 9, 12];

    for anchor in boundaries {
        for focus in boundaries {
            let selection = ByteSelection::new(anchor, focus);
            assert_eq!(selection.preserve_character_indices(text, text)?, selection);
        }
    }
    Ok(())
}

#[test]
fn clamps_each_endpoint_independently_and_collapses_when_both_exceed_length()
-> Result<(), EditingError> {
    for ((anchor, focus), (expected_anchor, expected_focus)) in [
        ((4, 1), (3, 3)),
        ((1, 4), (3, 3)),
        ((4, 0), (3, 0)),
        ((0, 4), (0, 3)),
    ] {
        assert_eq!(
            ByteSelection::new(anchor, focus).preserve_character_indices("abcd", "日")?,
            ByteSelection::new(expected_anchor, expected_focus)
        );
    }
    assert_eq!(
        ByteSelection::new(4, 0).preserve_character_indices("abcd", "")?,
        ByteSelection::new(0, 0)
    );
    Ok(())
}

#[test]
fn rejects_invalid_offsets_before_same_text_or_empty_after_shortcuts() {
    let invalid = [ByteSelection::new(2, 0), ByteSelection::new(0, 2)];
    for selection in invalid {
        assert!(matches!(
            selection.preserve_character_indices("⭐️", "⭐️"),
            Err(EditingError::InvalidByteOffset { .. })
        ));
        assert!(matches!(
            selection.preserve_character_indices("⭐️", ""),
            Err(EditingError::InvalidByteOffset { .. })
        ));
    }

    reject_out_of_range_endpoints();
}

fn reject_out_of_range_endpoints() {
    const ONE_BYTE_PAST_TEXT: usize = "日".len() + 1;
    for offset in [ONE_BYTE_PAST_TEXT, usize::MAX] {
        for selection in [ByteSelection::new(offset, 0), ByteSelection::new(0, offset)] {
            for after in ["日", ""] {
                assert!(matches!(
                    selection.preserve_character_indices("日", after),
                    Err(EditingError::InvalidByteOffset { offset: actual, len: 3 })
                        if actual == offset
                ));
            }
        }
    }
}
