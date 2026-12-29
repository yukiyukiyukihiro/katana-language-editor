const DECIMAL_RADIX: usize = 10;

pub(super) fn canonical_index(value: &str) -> Option<usize> {
    if value.is_empty() || (value.len() > 1 && value.starts_with('0')) {
        return None;
    }
    value.bytes().try_fold(0usize, |index, byte| {
        let digit = byte
            .checked_sub(b'0')
            .filter(|v| usize::from(*v) < DECIMAL_RADIX)?;
        index
            .checked_mul(DECIMAL_RADIX)?
            .checked_add(usize::from(digit))
    })
}
