mod admission;
mod cache_and_policy;
mod cache_separator_literals;
mod cache_separator_lookup;
mod edge_cases;
mod effects;
mod fixture;
mod host_state;
mod literals;
mod persistence;
mod records;
mod registration;
mod saved_json;
mod selection;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
