use super::{Input, Options, State, TestResult, Trigger, assert_hit, input, search, with_fs};
use std::fs;

#[test]
fn raw_spaces_and_unicode_vs16_return_exact_utf8_byte_range_and_full_line() -> TestResult {
    with_fs(|fixture| {
        let bytes = "ignored\r\n前 ⭐️ 後\r\n".as_bytes();
        let path = fixture.write("doc.md", bytes)?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, " ⭐️ ")?;
        assert_hit(&state, &path, 1, 3..11, "前 ⭐️ 後");
        assert_eq!(state.history(), &[" ⭐️ "]);
        assert_eq!(fs::read(path)?, bytes);
        Ok(())
    })
}

#[test]
fn variation_selector_is_not_normalized_out_of_the_key_or_history() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", "⭐️".as_bytes())?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "⭐️")?;
        assert_hit(&state, &path, 0, 0..6, "⭐️");
        assert_eq!(
            search(&mut state, &workspace, "⭐")?,
            super::Outcome::Recomputed
        );
        assert_hit(&state, &path, 0, 0..3, "⭐️");
        assert_eq!(state.history(), &["⭐", "⭐️"]);
        Ok(())
    })
}

#[test]
fn all_flag_combinations_use_actual_core_matching_behavior() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"cat CAT cats cot")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        for bits in 0..8 {
            let options = Options::new()
                .with_case_sensitive(bits & 1 != 0)
                .with_whole_word(bits & 2 != 0)
                .with_regex(bits & 4 != 0);
            let query = if options.regex { "c.t" } else { "cat" };
            let expected = expected_ranges(options);
            let mut state = State::default();
            state.update(
                Input {
                    options,
                    ..input(query, &workspace)
                },
                Trigger::Passive,
            )?;
            assert_eq!(actual_ranges(&state), expected, "flags: {bits}");
            assert!(state.validation().is_none());
        }
        Ok(())
    })
}

fn actual_ranges(state: &State) -> Vec<std::ops::Range<usize>> {
    state
        .report()
        .hits
        .iter()
        .map(|hit| hit.byte_range.clone())
        .collect()
}

fn expected_ranges(options: Options) -> Vec<std::ops::Range<usize>> {
    let mut ranges = std::iter::once(0..3).collect::<Vec<_>>();
    if !options.case_sensitive {
        ranges.push(4..7);
    }
    if !options.whole_word {
        ranges.push(8..11);
    }
    if options.regex {
        ranges.push(13..16);
    }
    ranges
}

#[test]
fn literal_regex_punctuation_is_not_reimplemented_by_the_host() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"a.b axb")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "a.b")?;
        assert_hit(&state, &path, 0, 0..3, "a.b axb");
        assert_eq!(state.history(), &["a.b"]);
        Ok(())
    })
}

#[test]
fn allow_noise_filter_is_owned_by_the_existing_content_search() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"#[allow(needle)]\nneedle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert_hit(&state, &path, 1, 0..6, "needle");
        search(&mut state, &workspace, "allow")?;
        assert_hit(&state, &path, 0, 2..7, "#[allow(needle)]");
        Ok(())
    })
}
