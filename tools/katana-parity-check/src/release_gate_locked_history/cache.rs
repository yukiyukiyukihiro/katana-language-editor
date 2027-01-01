use crate::fingerprint::sha256_raw_hex;

const CACHE: &[u8] =
    include_bytes!("../../../../scripts/testing/isolated-linux/with-dependency-cache.sh");
const COMPILER: &[u8] =
    include_bytes!("../../../../scripts/testing/isolated-linux/registry-rustc.sh");

/* WHY: 呼出行が同一でも別のプログラムを実行できるため、委譲先の変更は両方を再審査する。 */
pub(super) fn validate() -> Result<(), String> {
    validate_helpers(CACHE, COMPILER)
}

fn validate_helpers(cache: &[u8], compiler: &[u8]) -> Result<(), String> {
    for (name, bytes, expected) in [
        (
            "with-dependency-cache",
            cache,
            "df0524cc7cfd1b0dc4909d68eababd502fe330f05e3255e083fa07b3184ab011",
        ),
        (
            "registry-rustc",
            compiler,
            "e2236d4547291f6da62599d19365d6d9142712b9047376fc6769694520e0e5bc",
        ),
    ] {
        if sha256_raw_hex(bytes) != expected {
            return Err(format!("unreviewed isolated Linux helper: {name}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_cache_helpers_require_review() -> Result<(), String> {
        validate()?;
        assert!(validate_helpers(b"exit 0", COMPILER).is_err());
        assert!(validate_helpers(CACHE, b"exit 0").is_err());
        Ok(())
    }
}
