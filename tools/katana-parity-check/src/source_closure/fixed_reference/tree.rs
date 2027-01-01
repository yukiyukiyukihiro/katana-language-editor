use gix_hash::{Kind as HashKind, ObjectId};
use gix_object::{Data, Kind, ObjectRef};

use super::authority::PinnedGitSourceAuthority;

const GIT_MODE_TREE: u16 = 0o040000;
const GIT_MODE_REGULAR: u16 = 0o100644;
const GIT_MODE_EXECUTABLE: u16 = 0o100755;

impl PinnedGitSourceAuthority {
    pub(super) fn tree_id_at_path(&self, path: &str) -> Result<ObjectId, String> {
        let components = Self::checked_components(path)?;
        let mut tree_id = self.pinned_tree_id()?;
        for component in components {
            let (mode, oid) = self.verified_entry(&tree_id, component)?;
            if mode != GIT_MODE_TREE {
                return Err("directory path contains a non-tree entry".into());
            }
            tree_id = oid;
        }
        Ok(tree_id)
    }

    pub(super) fn resolve_tree_path(
        &self,
        mut tree_id: ObjectId,
        components: &[&str],
    ) -> Result<Vec<u8>, String> {
        for (index, component) in components.iter().enumerate() {
            let (mode, oid) = self.verified_entry(&tree_id, component)?;
            if index + 1 == components.len() {
                if mode != GIT_MODE_REGULAR && mode != GIT_MODE_EXECUTABLE {
                    return Err("final Git entry is not a regular blob".into());
                }
                return self.object_bytes(&oid, Kind::Blob);
            }
            if mode != GIT_MODE_TREE {
                return Err("intermediate Git entry is not a tree".into());
            }
            tree_id = oid;
        }
        Err("Git source path is empty".into())
    }

    fn verified_entry(
        &self,
        tree_id: &gix_hash::oid,
        name: &str,
    ) -> Result<(u16, ObjectId), String> {
        let tree = self.verified_object(tree_id, Kind::Tree)?;
        let decoded = Data::new(&tree.bytes, tree.kind, HashKind::Sha1)
            .decode()
            .map_err(|error| format!("decode complete Git tree: {error}"))?;
        let ObjectRef::Tree(decoded_tree) = decoded else {
            return Err("tree object decoded to a non-tree".into());
        };
        let mut matches = decoded_tree
            .entries
            .iter()
            .filter(|entry| entry.filename == name.as_bytes());
        let entry = matches
            .next()
            .ok_or_else(|| format!("Git tree entry not found: {name}"))?;
        if matches.next().is_some() {
            return Err(format!("duplicate Git tree entry: {name}"));
        }
        Ok((entry.mode.value(), entry.oid.to_owned()))
    }
}
