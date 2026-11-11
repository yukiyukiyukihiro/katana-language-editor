use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use std::fs;
use std::path::Path;

pub(super) const COMMIT: &str = "5312197bb0ab8116f80fed97ca2740b41ea4d39e";
pub(super) const BASE_BLOB: &str = "8eb65a80a0c6ab5f21ad044b9598081f4c2d5bd9";
pub(super) const EDITED_BLOB: &str = "c35d9e44092fa8908fd10f2d57d7fc866389d154";
pub(super) const BASE_SIZE: u64 = 198;
pub(super) const EDITED_SIZE: u64 = 200;
pub(super) const PACK_NAME: &str = "pack-203c38fc06baf55a23b012cfe70ab95a837755df.pack";
pub(super) const INDEX_NAME: &str = "pack-203c38fc06baf55a23b012cfe70ab95a837755df.idx";

pub(super) struct PackedFixture {
    pub(super) root:
        crate::capability_manifest::capability_manifest_test_fixtures::FixtureDirectory,
}

impl PackedFixture {
    pub(super) fn new() -> Result<Self, String> {
        Self::copy_pack(false)
    }

    pub(super) fn empty_pack() -> Result<Self, String> {
        Self::copy_pack(true)
    }

    fn copy_pack(truncate: bool) -> Result<Self, String> {
        let root = FixtureBuilder::root()?;
        let pack_dir = root.path().join(".git/objects/pack");
        fs::create_dir_all(&pack_dir).map_err(|error| error.to_string())?;
        let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/source_closure/fixed_reference/fixtures/owned-git-pack");
        let pack = pack_dir.join(PACK_NAME);
        fs::copy(fixture_dir.join(PACK_NAME), &pack).map_err(|error| error.to_string())?;
        fs::copy(fixture_dir.join(INDEX_NAME), pack_dir.join(INDEX_NAME))
            .map_err(|error| error.to_string())?;
        if truncate {
            fs::OpenOptions::new()
                .write(true)
                .open(&pack)
                .and_then(|file| file.set_len(0))
                .map_err(|error| error.to_string())?;
        }
        Ok(Self { root })
    }
}
