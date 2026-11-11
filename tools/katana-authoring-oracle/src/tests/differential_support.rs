pub const FIRST_BYTE_OFFSET: usize = 0;
pub const INITIAL_REVISION: u64 = 0;
pub const MAX_REPORTED_MISMATCHES: usize = 10;
pub const SINGLE_BYTE_OFFSET: usize = 1;
pub const MULTIBYTE_UTF8_LEN: usize = 2;

#[derive(Default)]
pub struct MismatchReport {
    pub total: usize,
    pub invalid_reference_cursors: usize,
    pub samples: Vec<String>,
}

pub struct CaseMismatch {
    pub details: String,
    pub invalid_reference_cursor: bool,
}

impl MismatchReport {
    pub fn record(&mut self, mismatch: CaseMismatch) {
        self.total += 1;
        if mismatch.invalid_reference_cursor {
            self.invalid_reference_cursors += 1;
        }
        if self.samples.len() < MAX_REPORTED_MISMATCHES {
            self.samples.push(mismatch.details);
        }
    }

    pub fn merge(&mut self, other: Self) {
        self.total += other.total;
        self.invalid_reference_cursors += other.invalid_reference_cursors;
        for sample in other.samples {
            if self.samples.len() == MAX_REPORTED_MISMATCHES {
                break;
            }
            self.samples.push(sample);
        }
    }
}

pub(super) struct Utf8Boundaries;

impl Utf8Boundaries {
    pub(super) fn collect(text: &str) -> Vec<usize> {
        (FIRST_BYTE_OFFSET..=text.len())
            .filter(|offset| text.is_char_boundary(*offset))
            .collect()
    }
}
