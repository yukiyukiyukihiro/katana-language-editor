#[path = "test_support/fixture.rs"]
mod fixture;

pub(super) use fixture::{Fixture, FixtureMutation, NESTED_PATH, fixture, from_sources, rejects};
