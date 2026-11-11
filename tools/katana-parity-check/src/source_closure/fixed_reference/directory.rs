use std::collections::HashSet;

use gix_hash::{Kind as HashKind, ObjectId};
use gix_object::{Data, Kind, ObjectRef, TreeRefIter};

use super::authority::PinnedGitSourceAuthority;

const MAX_DIRECTORY_ENTRIES: usize = 4096;
const MAX_KEY_BYTES: usize = 4096;
const MAX_KEYS_BYTES: usize = 8 * 1024 * 1024;
const GIT_MODE_TREE: u16 = 0o040000;
const GIT_MODE_REGULAR: u16 = 0o100644;
const GIT_MODE_EXECUTABLE: u16 = 0o100755;

#[derive(Default)]
struct DirectoryScan {
    recursive: bool,
    entries: usize,
    total_key_bytes: usize,
    pending: Vec<(String, ObjectId)>,
    paths: Vec<String>,
}

impl PinnedGitSourceAuthority {
    pub(super) fn directory_paths(&self, path: &str) -> Result<Vec<String>, String> {
        self.collect_directory_paths(path, false)
    }

    pub(super) fn directory_tree_paths(&self, path: &str) -> Result<Vec<String>, String> {
        self.collect_directory_paths(path, true)
    }

    fn collect_directory_paths(&self, path: &str, recursive: bool) -> Result<Vec<String>, String> {
        if path.len() > MAX_KEY_BYTES {
            return Err("directory path exceeds the key byte limit".into());
        }
        let mut scan = DirectoryScan {
            recursive,
            pending: vec![(path.to_owned(), self.tree_id_at_path(path)?)],
            ..DirectoryScan::default()
        };
        while let Some((path, tree)) = scan.pending.pop() {
            self.scan_directory(&path, &tree, &mut scan)?;
        }
        scan.paths.sort_unstable();
        Ok(scan.paths)
    }

    fn scan_directory(
        &self,
        path: &str,
        tree_id: &gix_hash::oid,
        scan: &mut DirectoryScan,
    ) -> Result<(), String> {
        let tree = self.verified_object(tree_id, Kind::Tree)?;
        let mut names = HashSet::new();
        for entry in TreeRefIter::from_bytes(&tree.bytes, HashKind::Sha1) {
            if scan.entries == MAX_DIRECTORY_ENTRIES {
                return Err("directory exceeds the entry limit".into());
            }
            scan.entries += 1;
            let entry =
                entry.map_err(|error| format!("decode complete Git directory tree: {error}"))?;
            let name = std::str::from_utf8(entry.filename)
                .map_err(|_| "directory entry name is not UTF-8")?;
            let key = checked_entry_key(
                path,
                name,
                entry.filename,
                &mut names,
                &mut scan.total_key_bytes,
            )?;
            self.record_directory_entry(scan, key, entry.mode.value(), entry.oid)?;
        }
        Ok(())
    }

    fn record_directory_entry(
        &self,
        scan: &mut DirectoryScan,
        key: String,
        mode: u16,
        oid: &gix_hash::oid,
    ) -> Result<(), String> {
        match mode {
            GIT_MODE_TREE if scan.recursive => scan.pending.push((key, oid.to_owned())),
            GIT_MODE_REGULAR | GIT_MODE_EXECUTABLE => {
                self.verify_directory_blob(oid)?;
                scan.paths.push(key);
            }
            _ => return Err("directory contains a non-regular Git entry".into()),
        }
        Ok(())
    }

    fn verify_directory_blob(&self, oid: &gix_hash::oid) -> Result<(), String> {
        let object = self.verified_object(oid, Kind::Blob)?;
        let blob = Data::new(&object.bytes, object.kind, HashKind::Sha1)
            .decode()
            .map_err(|error| format!("decode authenticated directory blob: {error}"))?;
        if !matches!(blob, ObjectRef::Blob(_)) {
            return Err("directory entry object is not a blob".into());
        }
        drop(blob);
        Ok(())
    }
}

fn checked_entry_key(
    path: &str,
    name: &str,
    raw_name: &[u8],
    names: &mut HashSet<Vec<u8>>,
    total_key_bytes: &mut usize,
) -> Result<String, String> {
    let key_bytes = path
        .len()
        .checked_add(1)
        .and_then(|length| length.checked_add(name.len()))
        .ok_or("directory entry key byte count overflow")?;
    if key_bytes > MAX_KEY_BYTES {
        return Err("directory entry key exceeds the byte limit".into());
    }
    let components = PinnedGitSourceAuthority::checked_components(name)?;
    *total_key_bytes = total_key_bytes
        .checked_add(key_bytes)
        .ok_or("directory key byte count overflow")?;
    if *total_key_bytes > MAX_KEYS_BYTES {
        return Err("directory keys exceed the aggregate byte limit".into());
    }
    if components.len() != 1 || name.chars().any(char::is_control) {
        return Err("directory entry name is invalid".into());
    }
    if !names.insert(raw_name.to_vec()) {
        return Err("directory entry name is duplicated".into());
    }
    Ok(format!("{path}/{name}"))
}
