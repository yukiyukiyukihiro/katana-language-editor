use super::parse_number;
use std::iter::Peekable;

#[test]
fn numeric_overflow_uses_release_wrapping_semantics() {
    let mut digits: Peekable<_> = "18446744073709551616".chars().peekable();
    assert_eq!(parse_number(&mut digits), 0);
}
