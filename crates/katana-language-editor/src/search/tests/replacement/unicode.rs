use crate::editing::{ByteSelection, DocumentSnapshot};
use crate::search::{SearchEngine, SearchOptions};
use std::error::Error;

struct Case {
    before: &'static str,
    query: &'static str,
    replacement: &'static str,
    selection: ByteSelection,
    current: (&'static str, ByteSelection),
    all: (&'static str, ByteSelection),
}

#[test]
fn current_and_all_keep_literal_scalar_endpoints_across_unicode_and_newlines()
-> Result<(), Box<dyn Error>> {
    for case in CASES {
        let before = DocumentSnapshot::new(case.before, case.selection, 7, false)?;
        let results = SearchEngine::search(&before, case.query, SearchOptions::default())?;
        assert!(!results.matches().is_empty());
        for (transaction, expected) in [
            (
                SearchEngine::replace_current(&before, &results, 0, case.replacement)?,
                case.current,
            ),
            (
                SearchEngine::replace_all(&before, &results, case.replacement)?,
                case.all,
            ),
        ] {
            let after = transaction.apply(&before)?;
            assert_eq!(after.text(), expected.0, "{}", case.before);
            assert_eq!(after.selection(), expected.1, "{}", case.before);
            assert_eq!(after.selection().validate(after.text())?, expected.1);
            assert_eq!(after.revision(), 8);
        }
    }
    Ok(())
}

const CASES: [Case; 8] = [
    Case {
        before: "日x本x",
        query: "x",
        replacement: "⭐️",
        selection: ByteSelection::new(8, 4),
        current: ("日⭐️本x", ByteSelection::new(12, 6)),
        all: ("日⭐️本⭐️", ByteSelection::new(12, 6)),
    },
    Case {
        before: "A⭐️B⭐️C",
        query: "A",
        replacement: "",
        selection: ByteSelection::new(7, 4),
        current: ("⭐️B⭐️C", ByteSelection::new(7, 6)),
        all: ("⭐️B⭐️C", ByteSelection::new(7, 6)),
    },
    Case {
        before: "Ae\u{301}B e\u{301}",
        query: "A",
        replacement: "日本",
        selection: ByteSelection::new(4, 2),
        current: ("日本e\u{301}B e\u{301}", ByteSelection::new(7, 6)),
        all: ("日本e\u{301}B e\u{301}", ByteSelection::new(7, 6)),
    },
    Case {
        before: "a\n日 a\n本",
        query: "a\n",
        replacement: "⭐️",
        selection: ByteSelection::new(8, 2),
        current: ("⭐️日 a\n本", ByteSelection::new(12, 6)),
        all: ("⭐️日 ⭐️本", ByteSelection::new(16, 6)),
    },
    Case {
        before: "a\r\n日 a\r\n本",
        query: "a\r\n",
        replacement: "⭐️",
        selection: ByteSelection::new(10, 3),
        current: ("⭐️日 a\r\n本", ByteSelection::new(16, 9)),
        all: ("⭐️日 ⭐️本", ByteSelection::new(19, 9)),
    },
    Case {
        before: "abcd",
        query: "bc",
        replacement: "日",
        selection: ByteSelection::new(4, 2),
        current: ("a日d", ByteSelection::new(5, 4)),
        all: ("a日d", ByteSelection::new(5, 4)),
    },
    Case {
        before: "ab ab",
        query: "ab",
        replacement: "日",
        selection: ByteSelection::new(5, 5),
        current: ("日 ab", ByteSelection::new(6, 6)),
        all: ("日 日", ByteSelection::new(7, 7)),
    },
    Case {
        before: "日",
        query: "日",
        replacement: "",
        selection: ByteSelection::new(3, 0),
        current: ("", ByteSelection::new(0, 0)),
        all: ("", ByteSelection::new(0, 0)),
    },
];
