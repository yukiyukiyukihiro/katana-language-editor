use super::PublicationPaths;
use std::{fs, path::Path};

/* WHY: このtransactionはI/Oだけを担い、Canonical公開の認証責務をproduction wrapperに限定する。 */
pub(in crate::source_closure::materializer) fn publish_transaction(
    paths: &PublicationPaths<'_>,
) -> Result<(), String> {
    let pairs = [
        (paths.source_temp, paths.source_output, "source-closure"),
        (paths.branch_temp, paths.branch_output, "branch-catalog"),
        (paths.action_temp, paths.action_output, "action-origins"),
        (paths.leaf_temp, paths.leaf_output, "leaf-manifest"),
        (
            paths.native_target_temp,
            paths.native_target_output,
            "source-derived-native-target",
        ),
        (
            paths.context_menu_temp,
            paths.context_menu_output,
            "context-menu-target-manifest",
        ),
    ];
    let mut published: Vec<(&str, &Path)> = Vec::new();
    for (temporary, output, name) in pairs {
        if let Err(error) = fs::rename(temporary, output) {
            return Err(rollback_message(&published, name, error));
        }
        published.push((name, output));
    }
    Ok(())
}

fn rollback_message(published: &[(&str, &Path)], name: &str, error: std::io::Error) -> String {
    let rollback_failures = published
        .iter()
        .filter_map(|(_, published_path)| {
            fs::remove_file(published_path)
                .err()
                .map(|rollback_error| format!("{}: {rollback_error}", published_path.display()))
        })
        .collect::<Vec<_>>();
    if rollback_failures.is_empty() {
        return format!(
            "failed to finalize {name} artifact: {error}; rolled back {} published artifacts",
            published.len()
        );
    }
    format!(
        "failed to finalize {name} artifact: {error}; rollback failed: {}",
        rollback_failures.join("; ")
    )
}
