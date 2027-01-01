mod filesystem;
mod policies;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
