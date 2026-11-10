use std::fmt::{self, Debug, Display};

type PassErrors<E> = Vec<(usize, E)>;

pub(crate) struct PassResults<T, E> {
    results: Vec<Result<T, E>>,
}

impl<T, E> Default for PassResults<T, E> {
    fn default() -> Self {
        Self {
            results: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub(crate) struct WholeResultFailure<E> {
    recorded: usize,
    completed: usize,
    errors: PassErrors<E>,
}

impl<E: Debug> Display for WholeResultFailure<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "root passes recorded={}, completed={}, errors={:?}",
            self.recorded, self.completed, self.errors
        )
    }
}

impl<E: Debug> std::error::Error for WholeResultFailure<E> {}

impl<T, E> PassResults<T, E> {
    pub(crate) fn record(&mut self, result: Result<T, E>) {
        self.results.push(result);
    }

    pub(crate) fn finish(self, completed: usize) -> Result<T, WholeResultFailure<E>> {
        let recorded = self.results.len();
        let mut errors = Vec::new();
        let mut last = None;
        for (index, result) in self.results.into_iter().enumerate() {
            match result {
                Ok(value) => last = Some(value),
                Err(error) => errors.push((index + 1, error)),
            }
        }
        if recorded == completed
            && recorded != 0
            && errors.is_empty()
            && let Some(value) = last
        {
            return Ok(value);
        }
        Err(WholeResultFailure {
            recorded,
            completed,
            errors,
        })
    }
}

#[cfg(test)]
#[path = "pass_results_tests.rs"]
mod tests;
