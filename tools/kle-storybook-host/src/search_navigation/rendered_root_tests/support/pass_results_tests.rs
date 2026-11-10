use super::PassResults;

const THREE_PASSES: usize = 3;

#[test]
fn all_success_returns_last() {
    let mut results = PassResults::<u8, &str>::default();
    results.record(Ok(1));
    results.record(Ok(2));
    assert_eq!(results.finish(2).ok(), Some(2));
}

#[test]
fn errors_are_ordered_and_not_hidden_by_success() -> Result<(), Box<dyn std::error::Error>> {
    let mut results = PassResults::default();
    results.record(Err::<u8, _>("first"));
    results.record(Ok(2));
    results.record(Err("third"));
    let error = results
        .finish(THREE_PASSES)
        .err()
        .ok_or("errors must fail")?;
    assert_eq!(error.errors, vec![(1, "first"), (THREE_PASSES, "third")]);
    assert_eq!(
        (error.recorded, error.completed),
        (THREE_PASSES, THREE_PASSES)
    );
    Ok(())
}

#[test]
fn early_error_followed_by_success_is_retained() -> Result<(), Box<dyn std::error::Error>> {
    let mut results = PassResults::default();
    results.record(Err::<u8, _>("early"));
    results.record(Ok(2));
    let error = results.finish(2).err().ok_or("early error must survive")?;
    assert_eq!(error.errors, vec![(1, "early")]);
    Ok(())
}

#[test]
fn late_error_is_retained() -> Result<(), Box<dyn std::error::Error>> {
    let mut results = PassResults::default();
    results.record(Ok::<u8, &str>(1));
    results.record(Err("late"));
    let error = results.finish(2).err().ok_or("late error must survive")?;
    assert_eq!(error.errors, vec![(2, "late")]);
    Ok(())
}

#[test]
fn multiple_errors_cannot_be_hidden_by_final_success() -> Result<(), Box<dyn std::error::Error>> {
    let mut results = PassResults::default();
    results.record(Err::<u8, _>("first"));
    results.record(Err("second"));
    results.record(Ok(2));
    let error = results
        .finish(THREE_PASSES)
        .err()
        .ok_or("all errors must survive")?;
    assert_eq!(error.errors, vec![(1, "first"), (2, "second")]);
    Ok(())
}

#[test]
fn excess_results_and_missing_roots_are_rejected() {
    for completed in [0, 1, THREE_PASSES] {
        let mut results = PassResults::<u8, &str>::default();
        results.record(Ok(1));
        results.record(Ok(2));
        assert!(results.finish(completed).is_err());
    }
    assert!(PassResults::<u8, &str>::default().finish(1).is_err());
}

#[test]
fn zero_and_mismatched_counts_fail() -> Result<(), Box<dyn std::error::Error>> {
    let empty = PassResults::<u8, &str>::default().finish(0);
    assert!(empty.is_err());
    let mut results = PassResults::<u8, &str>::default();
    results.record(Ok(1));
    let error = results.finish(2).err().ok_or("count must match")?;
    assert_eq!((error.recorded, error.completed), (1, 2));
    Ok(())
}
