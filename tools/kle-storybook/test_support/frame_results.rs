use std::{error::Error, fmt};

#[derive(Debug)]
pub(super) struct PassFailure<E> {
    recorded: usize,
    completed: usize,
    errors: Vec<(usize, E)>,
}

#[cfg(test)]
impl<E> PassFailure<E> {
    pub(super) fn recorded(&self) -> usize {
        self.recorded
    }

    pub(super) fn completed(&self) -> usize {
        self.completed
    }

    pub(super) fn errors(&self) -> &[(usize, E)] {
        &self.errors
    }
}

impl<E: fmt::Debug> fmt::Display for PassFailure<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "root passes recorded={}, completed={}, errors={:?}",
            self.recorded, self.completed, self.errors
        )
    }
}

impl<E: Error + 'static> Error for PassFailure<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.errors.first().map(|(_, error)| error as &dyn Error)
    }
}

pub(super) fn finish<T, E>(
    results: Vec<Result<T, E>>,
    completed: usize,
) -> Result<T, PassFailure<E>> {
    let recorded = results.len();
    let mut errors = Vec::new();
    let mut last = None;
    for (index, result) in results.into_iter().enumerate() {
        match result {
            Ok(frame) => last = Some(frame),
            Err(error) => errors.push((index, error)),
        }
    }
    if recorded != 0
        && recorded == completed
        && errors.is_empty()
        && let Some(frame) = last
    {
        return Ok(frame);
    }
    Err(PassFailure {
        recorded,
        completed,
        errors,
    })
}

#[cfg(test)]
mod tests {
    use super::finish;
    use std::error::Error;

    #[test]
    fn rejects_first_error_even_when_last_pass_succeeds() -> Result<(), Box<dyn Error>> {
        let failed = finish(vec![Err("first"), Ok(1)], 2)
            .err()
            .ok_or("first error hidden")?;
        assert_eq!(failed.errors(), [(0, "first")]);
        Ok(())
    }

    #[test]
    fn rejects_last_error_even_when_first_pass_succeeds() -> Result<(), Box<dyn Error>> {
        let failed = finish(vec![Ok(1), Err("last")], 2)
            .err()
            .ok_or("last error hidden")?;
        assert_eq!(failed.errors(), [(1, "last")]);
        Ok(())
    }

    #[test]
    fn preserves_all_error_indices() -> Result<(), Box<dyn Error>> {
        let failed = finish::<(), _>(vec![Err("first"), Err("last")], 1)
            .err()
            .ok_or("errors hidden")?;
        assert_eq!(failed.errors(), [(0, "first"), (1, "last")]);
        assert_eq!((failed.recorded(), failed.completed()), (2, 1));
        Ok(())
    }

    #[test]
    fn rejects_zero_recorded_passes() {
        assert!(finish::<(), ()>(Vec::new(), 0).is_err());
    }

    #[test]
    fn rejects_both_directions_of_count_mismatch() {
        assert!(finish::<_, ()>(vec![Ok(1)], 2).is_err());
        assert!(finish::<_, ()>(vec![Ok(1), Ok(2)], 1).is_err());
    }

    #[test]
    fn all_successful_passes_return_the_last_frame() -> Result<(), Box<dyn Error>> {
        assert_eq!(finish::<_, std::io::Error>(vec![Ok(1), Ok(2)], 2)?, 2);
        assert_eq!(finish::<_, std::io::Error>(vec![Ok(1)], 1)?, 1);
        Ok(())
    }

    #[test]
    fn source_is_the_original_typed_error() -> Result<(), Box<dyn Error>> {
        let failed = finish::<(), _>(vec![Err(std::io::Error::other("original"))], 1)
            .err()
            .ok_or("original error hidden")?;
        let source = failed.source().ok_or("missing root error")?;
        let source = source
            .downcast_ref::<std::io::Error>()
            .ok_or("wrong type")?;
        assert!(std::ptr::eq(source, &failed.errors[0].1));
        assert_eq!(source.to_string(), "original");
        Ok(())
    }
}
