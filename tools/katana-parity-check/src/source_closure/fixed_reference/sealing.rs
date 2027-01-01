use std::path::Path;

pub(super) struct ReferenceSealer;

impl ReferenceSealer {
    pub(super) fn seal_read_only(root: &Path) -> Result<(), String> {
        let mut paths = vec![root.to_path_buf()];
        while let Some(path) = paths.pop() {
            let metadata = std::fs::symlink_metadata(&path).map_err(|error| {
                format!(
                    "fixed reference metadata failed for {}: {error}",
                    path.display()
                )
            })?;
            seal_path_permissions(&path, &metadata)?;
            if metadata.is_dir() {
                for entry in std::fs::read_dir(&path).map_err(|error| {
                    format!(
                        "fixed reference directory read failed for {}: {error}",
                        path.display()
                    )
                })? {
                    let entry = entry.map_err(|error| {
                        format!(
                            "fixed reference directory entry failed for {}: {error}",
                            path.display()
                        )
                    })?;
                    paths.push(entry.path());
                }
            }
        }
        Ok(())
    }
}

fn seal_path_permissions(path: &Path, metadata: &std::fs::Metadata) -> Result<(), String> {
    if metadata.file_type().is_symlink() {
        return Ok(());
    }
    let mut permissions = metadata.permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).map_err(|error| {
        format!(
            "fixed reference permissions failed for {}: {error}",
            path.display()
        )
    })
}
