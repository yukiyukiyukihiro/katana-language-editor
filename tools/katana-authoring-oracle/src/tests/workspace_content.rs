use std::error::Error;

mod adapter;
mod boundaries;
mod contracts;
mod fixture;
mod matrix;
mod text_shapes;

type TestResult<T> = Result<T, Box<dyn Error>>;
