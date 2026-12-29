use super::*;

pub(super) const INVENTORY_PRODUCER_COUNT: usize = 5;
pub(super) const INVENTORY_COMMAND_COUNT: usize = 47;
pub(super) const COMMAND_FIELD_COUNT: usize = 7;

pub(super) fn fixed() -> Result<VerifiedSourceBytes, String> {
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    VerifiedSourceBytes::load(|path| sdk.read(path)).map_err(|error| error.to_string())
}
