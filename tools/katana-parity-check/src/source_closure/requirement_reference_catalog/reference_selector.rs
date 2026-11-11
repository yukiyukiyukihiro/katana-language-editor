use super::model::{Occurrence, ReferenceKind};

const RUST_SUFFIX: &str = ".rs";
const RUST_SYMBOL_DELIMITER: &str = ".rs:";

pub(super) enum ReferenceSelector<'a> {
    File(&'a str),
    FileAndSymbol { path: &'a str, symbol: &'a str },
}

impl<'a> ReferenceSelector<'a> {
    pub(super) fn parse(occurrence: &'a Occurrence) -> Option<Self> {
        let content = occurrence.content.as_str();
        match occurrence.kind {
            ReferenceKind::File if content.ends_with(RUST_SUFFIX) => Some(Self::File(content)),
            ReferenceKind::FileAndSymbol => {
                let file_end = content.find(RUST_SYMBOL_DELIMITER)? + RUST_SUFFIX.len();
                let (path, suffix) = content.split_at(file_end);
                let symbol = suffix
                    .strip_prefix("::")
                    .or_else(|| suffix.strip_prefix(':'))?;
                (!symbol.is_empty()).then_some(Self::FileAndSymbol { path, symbol })
            }
            _ => None,
        }
    }

    pub(super) fn path(&self) -> &'a str {
        match self {
            Self::File(path) | Self::FileAndSymbol { path, .. } => path,
        }
    }

    pub(super) fn symbol(&self) -> Option<&'a str> {
        match self {
            Self::File(_) => None,
            Self::FileAndSymbol { symbol, .. } => Some(symbol),
        }
    }
}
