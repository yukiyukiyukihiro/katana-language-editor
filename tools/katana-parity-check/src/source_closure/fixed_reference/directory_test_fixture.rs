use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use gix_object::{Kind, Write};
use std::fs;

const ODB_LIMIT: usize = super::MAX_OBJECT_BYTES;
const TREE_MODE: u32 = 0o040000;
const REGULAR_MODE: u32 = 0o100644;
const TRAILING_TREE_BYTE: u8 = 0xff;
const NULL_NAME_MARKER: &[u8] = b"nulXname";
const NULL_NAME_PREFIX: &[u8] = b"nul";

#[path = "directory_test_fixture/tree_mutation.rs"]
mod tree_mutation;
use self::tree_mutation::TreeMutation;

pub(super) struct Entry {
    pub(super) name: Vec<u8>,
    pub(super) mode: u32,
    pub(super) bytes: Vec<u8>,
}

pub(super) struct DirectoryFixture {
    pub(super) root:
        crate::capability_manifest::capability_manifest_test_fixtures::FixtureDirectory,
    pub(super) pin: String,
    pub(super) blob_ids: Vec<String>,
}

impl DirectoryFixture {
    pub(super) fn build(entries: Vec<Entry>) -> Result<Self, String> {
        Self::build_tree(entries, TreeMutation::None)
    }

    pub(super) fn build_with_trailing_tree_byte(entries: Vec<Entry>) -> Result<Self, String> {
        Self::build_tree(entries, TreeMutation::TrailingByte)
    }

    pub(super) fn build_with_null_name() -> Result<Self, String> {
        Self::build_tree(
            vec![regular(NULL_NAME_MARKER, b"x")],
            TreeMutation::NullName,
        )
    }

    fn build_tree(entries: Vec<Entry>, mutation: TreeMutation) -> Result<Self, String> {
        let root = FixtureBuilder::root()?;
        let objects = root.path().join(".git/objects");
        fs::create_dir_all(&objects).map_err(|error| error.to_string())?;
        let odb = Self::open_database(&root, &objects)?;
        let (blob_ids, tree) = Self::write_entries(&odb, entries)?;
        let directory_id = Self::write_directory_tree(&odb, tree, mutation)?;
        let root_id = Self::write_root_tree(&odb, directory_id)?;
        let commit_id = Self::write_commit(&odb, root_id)?;
        drop(odb);
        Ok(Self {
            root,
            pin: commit_id.to_string(),
            blob_ids,
        })
    }

    fn open_database(
        root: &crate::capability_manifest::capability_manifest_test_fixtures::FixtureDirectory,
        objects: &std::path::Path,
    ) -> Result<gix_odb::Handle, String> {
        gix_odb::at_opts(
            objects,
            gix_hash::Kind::Sha1,
            std::iter::empty(),
            gix_odb::store::init::Options {
                current_dir: Some(root.path().to_path_buf()),
                use_multi_pack_index: false,
                alloc_limit_bytes: Some(ODB_LIMIT),
                ..gix_odb::store::init::Options::default()
            },
        )
        .map_err(|error| error.to_string())
    }

    fn write_entries(
        odb: &gix_odb::Handle,
        entries: Vec<Entry>,
    ) -> Result<(Vec<String>, gix_object::Tree), String> {
        let mut blob_ids = Vec::new();
        let mut tree_entries = Vec::new();
        for entry in entries {
            let oid = odb
                .write_buf(Kind::Blob, &entry.bytes)
                .map_err(|error| error.to_string())?;
            blob_ids.push(oid.to_string());
            tree_entries.push(gix_object::tree::Entry {
                mode: gix_object::tree::EntryMode::try_from(entry.mode)
                    .map_err(|error| format!("invalid fixture mode: {error}"))?,
                filename: entry.name.into(),
                oid,
            });
        }
        tree_entries.sort();
        Ok((
            blob_ids,
            gix_object::Tree {
                entries: tree_entries,
            },
        ))
    }

    fn write_directory_tree(
        odb: &gix_odb::Handle,
        tree: gix_object::Tree,
        mutation: TreeMutation,
    ) -> Result<gix_hash::ObjectId, String> {
        let directory_id = if !matches!(mutation, TreeMutation::None) {
            use gix_object::WriteTo;
            let mut encoded = Vec::new();
            tree.write_to(&mut encoded)
                .map_err(|error| error.to_string())?;
            match mutation {
                TreeMutation::TrailingByte => encoded.push(TRAILING_TREE_BYTE),
                TreeMutation::NullName => tree_mutation::insert_null_name(&mut encoded)?,
                TreeMutation::None => return Err("unexpected unmodified tree fixture".into()),
            }
            odb.write_buf(Kind::Tree, &encoded)
                .map_err(|error| error.to_string())?
        } else {
            odb.write(&tree).map_err(|error| error.to_string())?
        };
        Ok(directory_id)
    }

    fn write_root_tree(
        odb: &gix_odb::Handle,
        directory_id: gix_hash::ObjectId,
    ) -> Result<gix_hash::ObjectId, String> {
        odb.write(&gix_object::Tree {
            entries: vec![gix_object::tree::Entry {
                mode: gix_object::tree::EntryMode::try_from(TREE_MODE)
                    .map_err(|error| error.to_string())?,
                filename: b"data".to_vec().into(),
                oid: directory_id,
            }],
        })
        .map_err(|error| error.to_string())
    }

    fn write_commit(
        odb: &gix_odb::Handle,
        root_id: gix_hash::ObjectId,
    ) -> Result<gix_hash::ObjectId, String> {
        odb.write(&gix_object::Commit {
            tree: root_id,
            parents: Default::default(),
            author: Default::default(),
            committer: Default::default(),
            encoding: None,
            message: b"directory fixture".to_vec().into(),
            extra_headers: Vec::new(),
        })
        .map_err(|error| error.to_string())
    }

    pub(super) fn authority(&self) -> Result<super::PinnedGitSourceAuthority, String> {
        super::PinnedGitSourceAuthority::for_test(self.root.path(), &self.pin, ODB_LIMIT)
    }

    pub(super) fn blob_path(&self, index: usize) -> std::path::PathBuf {
        let id = &self.blob_ids[index];
        self.root
            .path()
            .join(".git/objects")
            .join(&id[..2])
            .join(&id[2..])
    }
}

pub(super) fn entry(name: impl Into<Vec<u8>>, mode: u32, bytes: &[u8]) -> Entry {
    Entry {
        name: name.into(),
        mode,
        bytes: bytes.to_vec(),
    }
}

pub(super) fn regular(name: impl Into<Vec<u8>>, bytes: &[u8]) -> Entry {
    entry(name, REGULAR_MODE, bytes)
}
