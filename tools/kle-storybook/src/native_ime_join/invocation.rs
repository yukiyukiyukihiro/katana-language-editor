use super::io::{invalid, lowercase_hex, read_verified_json};
use super::schema::TrustedIndex;
use super::verifier::verify_index;
use std::{error::Error, ffi::OsString, fs, path::PathBuf};

const CHECKOUT_HEX_LENGTH: usize = 40;
const ARGUMENT_COUNT: usize = 6;

pub(crate) struct NativeImeJoin;

pub(super) struct ExpectedIdentity {
    pub(super) checkout_sha: String,
    pub(super) run_id: String,
    pub(super) attempt: String,
}

impl NativeImeJoin {
    pub(crate) fn verify(args: impl IntoIterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
        let [
            directory,
            index,
            digest,
            expected_checkout,
            expected_run_id,
            expected_attempt,
        ] = take_exact_fields(args)?;
        let expected =
            ExpectedIdentity::parse(expected_checkout, expected_run_id, expected_attempt)?;
        let path = PathBuf::from(directory);
        let index = PathBuf::from(index);
        let digest = digest
            .into_string()
            .map_err(|_| invalid("SHA-256 is not UTF-8"))?;
        if fs::canonicalize(&index)?.starts_with(fs::canonicalize(&path)?) {
            return Err(invalid("trusted index must be external to the candidate").into());
        }
        let index: TrustedIndex = read_verified_json(&index, &digest)?;
        verify_index(&path, &index, &expected)
    }
}

fn take_exact_fields(
    args: impl IntoIterator<Item = OsString>,
) -> Result<[OsString; ARGUMENT_COUNT], Box<dyn Error>> {
    let fields: Vec<OsString> = args.into_iter().take(ARGUMENT_COUNT + 1).collect();
    fields.try_into().map_err(|_| {
        invalid("expected exactly DIRECTORY INDEX SHA256 CHECKOUT_SHA RUN_ID ATTEMPT").into()
    })
}

impl ExpectedIdentity {
    pub(super) fn parse(
        checkout_sha: OsString,
        run_id: OsString,
        attempt: OsString,
    ) -> Result<Self, Box<dyn Error>> {
        let [Ok(checkout_sha), Ok(run_id), Ok(attempt)] =
            [checkout_sha, run_id, attempt].map(OsString::into_string)
        else {
            return Err(invalid("invalid expected run identity").into());
        };
        if !valid_identity(&checkout_sha, &run_id, &attempt) {
            return Err(invalid("invalid expected run identity").into());
        }
        Ok(Self {
            checkout_sha,
            run_id,
            attempt,
        })
    }
}

pub(super) fn valid_identity(checkout_sha: &str, run_id: &str, attempt: &str) -> bool {
    lowercase_hex(checkout_sha, CHECKOUT_HEX_LENGTH)
        && positive_decimal(run_id)
        && positive_decimal(attempt)
}

fn positive_decimal(value: &str) -> bool {
    !value.starts_with('0')
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<u64>().is_ok_and(|number| number > 0)
}
