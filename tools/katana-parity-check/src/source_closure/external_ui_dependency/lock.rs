#[path = "lock/parse.rs"]
mod parse;
#[path = "lock/resolution.rs"]
mod resolution;

pub(super) use parse::{parse_lock, parse_named_lock};
#[cfg(test)]
pub(super) use resolution::resolve_package_archive;
pub(super) use resolution::{resolve_named_package_archive, resolve_named_package_root};

#[derive(Clone, Debug, Default)]
pub(super) struct LockPackage {
    pub(super) version: String,
    pub(super) source: String,
    pub(super) checksum: String,
    pub(super) lock_sha256: String,
}
