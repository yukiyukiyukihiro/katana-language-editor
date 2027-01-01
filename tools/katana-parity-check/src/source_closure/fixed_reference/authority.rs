use std::io::Read;
use std::path::{Path, PathBuf};

use gix_hash::{Kind, ObjectId};
use gix_object::{Data, FindExt, Kind as ObjectKind, ObjectRef};
use gix_odb::{HeaderExt, store::init::Options};

use crate::source_closure::operational_input::FIXED_KATANA_REVISION;

pub(super) const MAX_OBJECT_BYTES: usize = 256 * 1024 * 1024;
const SHA1_HEX_LENGTH: usize = Kind::Sha1.len_in_hex();

pub(super) struct PinnedGitSourceAuthority {
    odb: gix_odb::Handle,
    commit: ObjectId,
    limit: usize,
}

pub(super) struct VerifiedObject {
    pub(super) kind: gix_object::Kind,
    pub(super) bytes: Vec<u8>,
}

impl PinnedGitSourceAuthority {
    pub(super) fn pinned_tree_id(&self) -> Result<ObjectId, String> {
        let commit_data = self.verified_object(&self.commit, ObjectKind::Commit)?;
        let decoded = Data::new(&commit_data.bytes, commit_data.kind, Kind::Sha1)
            .decode()
            .map_err(|error| format!("decode pinned commit: {error}"))?;
        let ObjectRef::Commit(commit) = decoded else {
            return Err("pinned object is not a commit".into());
        };
        Ok(commit.tree().to_owned())
    }

    pub(super) fn production(root: &Path) -> Result<Self, String> {
        Self::open(root, FIXED_KATANA_REVISION, MAX_OBJECT_BYTES)
    }

    #[cfg(test)]
    fn for_test(root: &Path, independent_pin: &str, limit: usize) -> Result<Self, String> {
        if limit == 0 || limit > MAX_OBJECT_BYTES {
            return Err("invalid private fixture allocation limit".into());
        }
        Self::open(root, independent_pin, limit)
    }

    fn open(root: &Path, revision: &str, limit: usize) -> Result<Self, String> {
        let root = root
            .canonicalize()
            .map_err(|error| format!("root canonicalize: {error}"))?;
        let canonical_objects = Self::canonical_objects_directory(&root)?;
        let commit = ObjectId::from_hex(revision.as_bytes())
            .map_err(|error| format!("fixed commit id: {error}"))?;
        if commit.kind() != Kind::Sha1 || revision.len() != SHA1_HEX_LENGTH {
            return Err("fixed revision must be a full SHA-1 object id".into());
        }
        let odb = gix_odb::at_opts(
            canonical_objects,
            Kind::Sha1,
            std::iter::empty(),
            Options {
                current_dir: Some(root),
                use_multi_pack_index: false,
                alloc_limit_bytes: Some(limit),
                ..Options::default()
            },
        )
        .map_err(|error| format!("open fixed Git object database: {error}"))?;
        let authority = Self { odb, commit, limit };
        authority.verified_object(&authority.commit, gix_object::Kind::Commit)?;
        Ok(authority)
    }

    fn canonical_objects_directory(root: &Path) -> Result<PathBuf, String> {
        let git_dir = root.join(".git");
        let metadata = std::fs::symlink_metadata(&git_dir)
            .map_err(|error| format!(".git metadata: {error}"))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err("fixed reference must have a real local .git directory".into());
        }
        Self::reject_control_files(&git_dir)?;
        let objects = git_dir.join("objects");
        let metadata = std::fs::symlink_metadata(&objects)
            .map_err(|error| format!("objects metadata: {error}"))?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err("Git objects must be a real local directory".into());
        }
        let canonical_objects = objects
            .canonicalize()
            .map_err(|error| format!("objects canonicalize: {error}"))?;
        if canonical_objects != root.join(".git/objects") {
            return Err("Git objects directory escapes the fixed checkout".into());
        }
        Ok(canonical_objects)
    }

    pub(super) fn read_path(&self, path: &str) -> Result<Vec<u8>, String> {
        let components = Self::checked_components(path)?;
        self.resolve_tree_path(self.pinned_tree_id()?, &components)
    }

    /* WHY: 比較したcheckout bytesだけを認証し、後続の再読込へ認証結果を流用させない。 */
    pub(super) fn verify_checkout_file(&self, root: &Path, path: &str) -> Result<(), String> {
        let blob = self.read_path(path)?;
        Self::checkout_matches(root, path, &blob, self.limit)
    }

    pub(super) fn checkout_matches(
        root: &Path,
        relative: &str,
        expected: &[u8],
        limit: usize,
    ) -> Result<(), String> {
        if limit > MAX_OBJECT_BYTES {
            return Err("checkout comparison limit exceeds the object size limit".into());
        }
        let components = Self::checked_components(relative)?;
        let mut path = PathBuf::from(root);
        for component in components {
            path.push(component);
        }
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("checkout file metadata: {error}"))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err("checkout path is not a regular file".into());
        }
        let file =
            std::fs::File::open(&path).map_err(|error| format!("open checkout file: {error}"))?;
        let mut actual = Vec::new();
        file.take(limit as u64 + 1)
            .read_to_end(&mut actual)
            .map_err(|error| format!("read checkout file: {error}"))?;
        if actual.len() > limit {
            return Err("checkout file exceeds the object size limit".into());
        }
        if actual != expected {
            return Err("checkout file differs from its authenticated Git blob".into());
        }
        Ok(())
    }

    pub(super) fn verified_object(
        &self,
        oid: &gix_hash::oid,
        expected_kind: gix_object::Kind,
    ) -> Result<VerifiedObject, String> {
        let header = self
            .odb
            .header(oid)
            .map_err(|error| format!("read object header: {error}"))?;
        if header.kind() != expected_kind || header.size() > self.limit as u64 {
            return Err("Git object kind or declared size is invalid".into());
        }
        let mut buffer = Vec::new();
        let found = self
            .odb
            .find(oid, &mut buffer)
            .map_err(|error| format!("read Git object: {error}"))?;
        if found.kind != expected_kind
            || found.data.len() > self.limit
            || found.data.len() as u64 != header.size()
        {
            return Err("Git object actual size or kind is invalid".into());
        }
        found
            .verify_checksum(oid)
            .map_err(|error| format!("Git object checksum: {error}"))?;
        Ok(VerifiedObject {
            kind: expected_kind,
            bytes: found.data.to_vec(),
        })
    }

    pub(super) fn object_bytes(
        &self,
        oid: &gix_hash::oid,
        expected_kind: gix_object::Kind,
    ) -> Result<Vec<u8>, String> {
        let object = self.verified_object(oid, expected_kind)?;
        let decoded = gix_object::Data::new(&object.bytes, object.kind, Kind::Sha1)
            .decode()
            .map_err(|error| format!("decode authenticated object: {error}"))?;
        if !matches!(decoded, ObjectRef::Blob(_)) || expected_kind != gix_object::Kind::Blob {
            return Err("final authenticated object is not a blob".into());
        }
        drop(decoded);
        Ok(object.bytes)
    }
}

#[cfg(test)]
#[path = "authority_tests.rs"]
mod tests;
