use super::seal_read_only;
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

const WRITE_BITS: u32 = 0o222;
const MODE_BITS_MASK: u32 = 0o7777;

struct RestoreModes(Vec<(PathBuf, u32)>);

impl RestoreModes {
    fn capture(paths: &[&Path]) -> std::io::Result<Self> {
        Ok(Self(
            paths
                .iter()
                .map(|path| {
                    Ok((
                        path.to_path_buf(),
                        fs::symlink_metadata(path)?.permissions().mode() & MODE_BITS_MASK,
                    ))
                })
                .collect::<std::io::Result<_>>()?,
        ))
    }

    fn restore(&self) -> std::io::Result<()> {
        for (path, mode) in &self.0 {
            fs::set_permissions(path, fs::Permissions::from_mode(*mode))?;
        }
        Ok(())
    }
}

impl Drop for RestoreModes {
    fn drop(&mut self) {
        for (path, mode) in &self.0 {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(*mode));
        }
    }
}

fn mode(path: &Path) -> std::io::Result<u32> {
    Ok(fs::symlink_metadata(path)?.permissions().mode() & MODE_BITS_MASK)
}

fn file_snapshot(path: &Path) -> std::io::Result<(u32, Vec<u8>)> {
    Ok((mode(path)?, fs::read(path)?))
}

struct SymlinkCase {
    root: PathBuf,
    internal_file: PathBuf,
    internal_dir: PathBuf,
    external_dir: PathBuf,
    external_file: PathBuf,
    external_child: PathBuf,
    links: Vec<PathBuf>,
}

struct ExternalSnapshot {
    directory_mode: u32,
    file: (u32, Vec<u8>),
    child: (u32, Vec<u8>),
}

fn symlink_case(root: &Path, external: &Path) -> std::io::Result<SymlinkCase> {
    let root = root.join("checkout");
    let internal_file = root.join("internal-file");
    let internal_dir = root.join("internal-dir");
    let external_file = external.join("target");
    let external_child = external.join("child");
    fs::create_dir(&root)?;
    fs::create_dir(&internal_dir)?;
    fs::write(&internal_file, b"internal")?;
    create_external_targets(&external_file, &external_child)?;
    let links = create_symlinks(&root, external, &external_file)?;
    Ok(SymlinkCase {
        root,
        internal_file,
        internal_dir,
        external_dir: external.to_path_buf(),
        external_file,
        external_child,
        links,
    })
}

fn create_external_targets(file: &Path, child: &Path) -> std::io::Result<()> {
    fs::write(file, b"external")?;
    fs::write(child, b"must not be traversed")
}

fn create_symlinks(
    root: &Path,
    external: &Path,
    external_file: &Path,
) -> std::io::Result<Vec<PathBuf>> {
    [
        ("internal-link", Path::new("internal-file")),
        ("external-file-link", external_file),
        ("external-dir-link", external),
        ("dangling-link", Path::new("missing-target")),
    ]
    .into_iter()
    .map(|(name, target)| {
        let link = root.join(name);
        symlink(target, &link).map(|()| link)
    })
    .collect()
}

fn snapshot_external(case: &SymlinkCase) -> std::io::Result<ExternalSnapshot> {
    Ok(ExternalSnapshot {
        directory_mode: mode(&case.external_dir)?,
        file: file_snapshot(&case.external_file)?,
        child: file_snapshot(&case.external_child)?,
    })
}

fn assert_external_untouched(case: &SymlinkCase, before: &ExternalSnapshot) -> std::io::Result<()> {
    assert_eq!(mode(&case.external_dir)?, before.directory_mode);
    assert_eq!(file_snapshot(&case.external_file)?, before.file);
    assert_eq!(file_snapshot(&case.external_child)?, before.child);
    Ok(())
}

fn assert_links_untouched(case: &SymlinkCase, link_modes: &[u32]) -> std::io::Result<()> {
    for (link, expected_mode) in case.links.iter().zip(link_modes) {
        assert!(fs::symlink_metadata(link)?.file_type().is_symlink());
        assert_eq!(mode(link)?, *expected_mode);
    }
    Ok(())
}

#[test]
fn sealing_preserves_execute_bits() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = FixtureBuilder::root().map_err(std::io::Error::other)?;
    let root = fixture.path();
    let file = root.join("executable");
    fs::write(&file, b"fixture")?;
    fs::set_permissions(&file, fs::Permissions::from_mode(0o751))?;
    let restore = RestoreModes::capture(&[root, file.as_path()])?;

    seal_read_only(root).map_err(std::io::Error::other)?;

    assert_eq!(mode(&file)?, 0o551);
    assert_eq!(mode(root)? & WRITE_BITS, 0);
    restore.restore()?;
    Ok(())
}

#[test]
fn sealing_does_not_follow_symlinks() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = FixtureBuilder::root().map_err(std::io::Error::other)?;
    let outside_fixture = FixtureBuilder::root().map_err(std::io::Error::other)?;
    let external = outside_fixture.path();
    let case = symlink_case(fixture.path(), external)?;
    let restore = RestoreModes::capture(&[
        case.root.as_path(),
        case.internal_file.as_path(),
        case.internal_dir.as_path(),
    ])?;
    let internal_before = mode(&case.internal_file)?;
    let external_before = snapshot_external(&case)?;
    let link_modes = case
        .links
        .iter()
        .map(|link| mode(link))
        .collect::<Result<Vec<_>, _>>()?;
    seal_read_only(&case.root).map_err(std::io::Error::other)?;
    assert_eq!(mode(&case.internal_file)?, internal_before & !WRITE_BITS);
    assert_eq!(mode(&case.internal_dir)? & WRITE_BITS, 0);
    assert_external_untouched(&case, &external_before)?;
    assert_links_untouched(&case, &link_modes)?;
    restore.restore()?;
    Ok(())
}
