use super::workspace_key;
use std::path::Path;

#[test]
fn fnv_keys_match_independent_literals_without_path_normalization() {
    for (input, expected) in [
        ("", "cbf29ce484222325"),
        ("a", "af63dc4c8601ec8c"),
        ("a/", "af63dc4c8601ec8c"),
        ("a//", "89bf907b54518f9"),
        ("a\\", "af63dc4c8601ec8c"),
        ("a///", "e620fe19046933a2"),
        ("a\\\\", "89c2607b5456570"),
        ("é", "ac21707b7181e01"),
        (".", "af63a34c86018bb1"),
        ("..", "7da1a07b4a03f2d"),
    ] {
        assert!(workspace_key(Path::new(input)) == expected, "{input:?}");
    }
}
