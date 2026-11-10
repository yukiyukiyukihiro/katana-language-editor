use super::{Case, TestResult, json, raw, stages, with_fixture};

#[test]
fn raw91_empty_and_existing_only_add_save_raw_index_without_activating() -> TestResult {
    for existing_only in [false, true] {
        with_fixture(|f| {
            let case = Case::new(f)?;
            let report = f.c_add("unknown", members(&case, existing_only), false);
            stages::success(&report.save_before_open?);
            assert!(report.to_open.is_empty());
            assert!(report.first.is_none());
            assert!(report.enqueued.is_empty());
            raw(f);
            let pins = [true, false, false, false, false, !existing_only];
            case.preserved(f, &[0, 1, 2, 3, 4, 5], &pins)?;
            case.unchanged_queue(f);
            json(
                f,
                &case.tabs(&[0, 1, 2, 3, 4, 5], &pins),
                91,
                None,
                &["x".into()],
            )
        })?;
    }
    Ok(())
}

fn members(case: &Case, existing_only: bool) -> Vec<std::path::PathBuf> {
    if existing_only {
        vec![
            case.six.paths[5].clone(),
            case.six.paths[5].clone(),
            case.six.paths[3].clone(),
        ]
    } else {
        vec![]
    }
}
