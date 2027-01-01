use sha2::{Digest, Sha256};

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_raw_hex(bytes))
}

pub(super) fn sha256_raw_hex(bytes: &[u8]) -> String {
    digest_bytes_hex(&Sha256::digest(bytes))
}

pub(super) fn digest_bytes_hex(digest: &[u8]) -> String {
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::{sha256_hex, sha256_raw_hex};

    #[test]
    fn sha256_known_vectors_preserve_raw_and_prefixed_forms() {
        for (input, raw) in [
            (
                b"".as_slice(),
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                b"abc".as_slice(),
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
        ] {
            assert_eq!(sha256_raw_hex(input), raw);
            assert_eq!(sha256_hex(input), format!("sha256:{raw}"));
        }
    }
}
