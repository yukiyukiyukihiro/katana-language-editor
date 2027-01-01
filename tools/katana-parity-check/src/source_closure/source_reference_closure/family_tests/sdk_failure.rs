use super::support::{positive, with_fixture};
use crate::source_closure::fixed_reference::{SdkSourceRoot, fixed_reference_root};
use crate::source_closure::operational_input::FIXED_KATANA_REVISION;
use gix_object::{Kind, Write};

const SDK_OBJECT_ALLOCATION_LIMIT: usize = 256 * 1024 * 1024;

#[test]
fn broken_explicit_sdk_is_not_rescued_by_a_working_default_or_embedded_capture()
-> Result<(), String> {
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        let directory =
            crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder::root()
                .map_err(|e| e.to_string())?;
        let root = directory.path().join("owned-source-sdk");
        let sdk = commit_without_tree(&root)?;
        let read = sdk.read("crates/katana-ui/src/state/command_inventory/file_commands.rs");
        let result = fixture.binding.validate_sdk_with_context(
            &fixture.source,
            &fixture.branches,
            &fixture.source_bytes,
            &sdk,
            context,
        );
        assert!(read.is_err(), "actual provided SDK read must fail");
        assert!(
            result.is_err(),
            "working original fixture must not rescue explicit SDK failure"
        );
        Ok(())
    })
}

fn commit_without_tree(root: &std::path::Path) -> Result<SdkSourceRoot, String> {
    let commit = authentic_commit()?;
    let objects = root.join(".git/objects");
    std::fs::create_dir_all(&objects).map_err(|e| e.to_string())?;
    let odb = gix_odb::at_opts(
        &objects,
        gix_hash::Kind::Sha1,
        std::iter::empty(),
        gix_odb::store::init::Options {
            current_dir: Some(root.to_path_buf()),
            use_multi_pack_index: false,
            alloc_limit_bytes: Some(SDK_OBJECT_ALLOCATION_LIMIT),
            ..gix_odb::store::init::Options::default()
        },
    )
    .map_err(|e| e.to_string())?;
    let id = odb
        .write_buf(Kind::Commit, &commit)
        .map_err(|e| e.to_string())?;
    assert_eq!(id.to_string(), FIXED_KATANA_REVISION);
    drop(odb);
    SdkSourceRoot::open(root)
}

fn authentic_commit() -> Result<Vec<u8>, String> {
    let output = crate::system::ProcessService::create_command("git")
        .arg("-C")
        .arg(fixed_reference_root()?)
        .args(["cat-file", "commit", FIXED_KATANA_REVISION])
        .output()
        .map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "cannot read authentic pinned commit: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    assert!(!output.stdout.is_empty());
    Ok(output.stdout)
}
