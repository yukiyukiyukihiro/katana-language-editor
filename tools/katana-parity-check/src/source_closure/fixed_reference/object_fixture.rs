use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use std::fs;

const FIXTURE_LIMIT: usize = 256;
const MODE_REGULAR: u32 = 0o100644;
const TRAILING_TREE_BYTE: u8 = 0xff;

pub(super) struct ObjectFixture {
    pub(super) root:
        crate::capability_manifest::capability_manifest_test_fixtures::FixtureDirectory,
    pub(super) pin: String,
    pub(super) blob_id: String,
    tree_id: String,
}

impl ObjectFixture {
    pub(super) fn new(payload: Vec<u8>) -> Result<Self, String> {
        Self::build(&payload, &[MODE_REGULAR], false)
    }

    pub(super) fn with_entries(payload: &[u8], modes: &[u32]) -> Result<Self, String> {
        Self::build(payload, modes, false)
    }

    pub(super) fn with_trailing_tree_byte(payload: &[u8]) -> Result<Self, String> {
        Self::build(payload, &[MODE_REGULAR], true)
    }

    fn build(payload: &[u8], modes: &[u32], trailing_tree_byte: bool) -> Result<Self, String> {
        let root = FixtureBuilder::root()?;
        let objects_dir = root.path().join(".git/objects");
        fs::create_dir_all(&objects_dir).map_err(|error| error.to_string())?;
        let odb = Self::open_database(&root, &objects_dir)?;
        let blob_id = Self::write_blob(&odb, payload)?;
        let tree_id = Self::write_payload_tree(&odb, blob_id, modes, trailing_tree_byte)?;
        let commit_id = Self::write_commit(&odb, tree_id)?;
        drop(odb);
        Ok(Self {
            root,
            pin: commit_id.to_string(),
            blob_id: blob_id.to_string(),
            tree_id: tree_id.to_string(),
        })
    }

    fn open_database(
        root: &crate::capability_manifest::capability_manifest_test_fixtures::FixtureDirectory,
        objects_dir: &std::path::Path,
    ) -> Result<gix_odb::Handle, String> {
        gix_odb::at_opts(
            objects_dir,
            gix_hash::Kind::Sha1,
            std::iter::empty(),
            gix_odb::store::init::Options {
                current_dir: Some(root.path().to_path_buf()),
                use_multi_pack_index: false,
                alloc_limit_bytes: Some(FIXTURE_LIMIT),
                ..gix_odb::store::init::Options::default()
            },
        )
        .map_err(|error| error.to_string())
    }

    fn write_blob(odb: &gix_odb::Handle, payload: &[u8]) -> Result<gix_hash::ObjectId, String> {
        use gix_object::{Kind, Write};
        odb.write_buf(Kind::Blob, payload)
            .map_err(|error| error.to_string())
    }

    fn write_payload_tree(
        odb: &gix_odb::Handle,
        blob_id: gix_hash::ObjectId,
        modes: &[u32],
        trailing_tree_byte: bool,
    ) -> Result<gix_hash::ObjectId, String> {
        use gix_object::{Write, WriteTo};
        let tree = gix_object::Tree {
            entries: modes
                .iter()
                .map(|mode| {
                    Ok(gix_object::tree::Entry {
                        mode: gix_object::tree::EntryMode::try_from(*mode)
                            .map_err(|error| format!("invalid fixture mode: {error}"))?,
                        filename: b"Cargo.lock".to_vec().into(),
                        oid: blob_id,
                    })
                })
                .collect::<Result<Vec<_>, String>>()?,
        };
        if trailing_tree_byte {
            let mut encoded = Vec::new();
            tree.write_to(&mut encoded)
                .map_err(|error| error.to_string())?;
            encoded.push(TRAILING_TREE_BYTE);
            odb.write_buf(gix_object::Kind::Tree, &encoded)
                .map_err(|error| error.to_string())
        } else {
            odb.write(&tree).map_err(|error| error.to_string())
        }
    }

    fn write_commit(
        odb: &gix_odb::Handle,
        tree_id: gix_hash::ObjectId,
    ) -> Result<gix_hash::ObjectId, String> {
        use gix_object::Write;
        let commit = gix_object::Commit {
            tree: tree_id,
            parents: Default::default(),
            author: Default::default(),
            committer: Default::default(),
            encoding: None,
            message: b"fixture".to_vec().into(),
            extra_headers: Vec::new(),
        };
        odb.write(&commit).map_err(|error| error.to_string())
    }

    pub(super) fn overwrite_object(
        &self,
        kind: gix_object::Kind,
        id: &str,
        payload: &[u8],
    ) -> Result<(), String> {
        use gix_object::Write;
        let odb = gix_odb::at_opts(
            self.root.path().join(".git/objects"),
            gix_hash::Kind::Sha1,
            std::iter::empty(),
            gix_odb::store::init::Options {
                current_dir: Some(self.root.path().to_path_buf()),
                use_multi_pack_index: false,
                alloc_limit_bytes: Some(FIXTURE_LIMIT),
                ..gix_odb::store::init::Options::default()
            },
        )
        .map_err(|error| error.to_string())?;
        let replacement = odb
            .write_buf(kind, payload)
            .map_err(|error| format!("write replacement object: {error}"))?;
        drop(odb);
        self.replace_owned_object(id, &replacement.to_string())
    }

    pub(super) fn overwrite_with_object<T: gix_object::WriteTo>(
        &self,
        id: &str,
        object: &T,
    ) -> Result<(), String> {
        use gix_object::Write;
        let odb = gix_odb::at_opts(
            self.root.path().join(".git/objects"),
            gix_hash::Kind::Sha1,
            std::iter::empty(),
            gix_odb::store::init::Options {
                current_dir: Some(self.root.path().to_path_buf()),
                use_multi_pack_index: false,
                alloc_limit_bytes: Some(FIXTURE_LIMIT),
                ..gix_odb::store::init::Options::default()
            },
        )
        .map_err(|error| error.to_string())?;
        let replacement = odb.write(object).map_err(|error| error.to_string())?;
        drop(odb);
        self.replace_owned_object(id, &replacement.to_string())
    }

    fn replace_owned_object(&self, id: &str, replacement_id: &str) -> Result<(), String> {
        if id == replacement_id {
            return Err(format!("replacement object has the original OID {id}"));
        }
        /* WHY: SDKのloose objectはUnixで読取専用のため、所有fixture内だけ削除して改変物を置く。 */
        fs::remove_file(self.loose_object_path(id))
            .map_err(|error| format!("remove owned object {id}: {error}"))?;
        fs::copy(
            self.loose_object_path(replacement_id),
            self.loose_object_path(id),
        )
        .map(|_| ())
        .map_err(|error| format!("copy replacement object {replacement_id} to {id}: {error}"))
    }

    pub(super) fn tree_id(&self) -> &str {
        &self.tree_id
    }

    pub(super) fn loose_object_path(&self, id: &str) -> std::path::PathBuf {
        self.root
            .path()
            .join(".git/objects")
            .join(&id[..2])
            .join(&id[2..])
    }
}
