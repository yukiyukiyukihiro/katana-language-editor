use crate::WorkspaceSearchEntry;
use std::cmp::Ordering;
use std::path::Path;
const DECIMAL_RADIX: u64 = 10;

pub(super) enum ScannedEntry {
    File(std::path::PathBuf),
    Directory {
        path: std::path::PathBuf,
        children: Vec<Self>,
    },
}

impl ScannedEntry {
    pub(super) fn into_public(self) -> WorkspaceSearchEntry {
        match self {
            Self::File(path) => WorkspaceSearchEntry::File(path),
            Self::Directory { path, children } => WorkspaceSearchEntry::Directory {
                path,
                children: children.into_iter().map(Self::into_public).collect(),
            },
        }
    }

    fn path(&self) -> &Path {
        match self {
            Self::File(path) | Self::Directory { path, .. } => path,
        }
    }
}

pub(super) fn compare_entries(left: &ScannedEntry, right: &ScannedEntry) -> Ordering {
    match (left, right) {
        (ScannedEntry::Directory { .. }, ScannedEntry::File(_)) => Ordering::Less,
        (ScannedEntry::File(_), ScannedEntry::Directory { .. }) => Ordering::Greater,
        _ => compare_natural(
            &left.path().to_string_lossy(),
            &right.path().to_string_lossy(),
        ),
    }
}

fn compare_natural(left: &str, right: &str) -> Ordering {
    let mut left = left.chars().peekable();
    let mut right = right.chars().peekable();
    loop {
        match (left.peek(), right.peek()) {
            (Some(a), Some(b)) if a.is_ascii_digit() && b.is_ascii_digit() => {
                let order = parse_number(&mut left).cmp(&parse_number(&mut right));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(a), Some(b)) if a != b => return a.cmp(b),
            (Some(_), Some(_)) => {
                left.next();
                right.next();
            }
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (None, None) => return Ordering::Equal,
        }
    }
}

fn parse_number(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> u64 {
    let mut value = 0u64;
    while let Some(digit) = chars.peek().copied().filter(char::is_ascii_digit) {
        value = value
            .wrapping_mul(DECIMAL_RADIX)
            .wrapping_add(u64::from(digit as u8 - b'0'));
        chars.next();
    }
    value
}

#[cfg(test)]
#[path = "ordering_tests.rs"]
mod tests;
