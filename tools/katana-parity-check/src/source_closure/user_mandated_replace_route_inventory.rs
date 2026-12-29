use super::UI_ROOT;
use crate::source_closure::fingerprint::sha256_hex;

pub(in super::super) fn inventory_sha256<'a>(
    files: impl Iterator<Item = (&'a str, &'a str)>,
) -> String {
    let mut inventory = String::new();
    for (path, hash) in files.filter(|(path, _)| is_ui_source(path)) {
        inventory.push_str(path);
        inventory.push('\0');
        inventory.push_str(hash);
        inventory.push('\n');
    }
    sha256_hex(inventory.as_bytes())
}

pub(super) fn is_ui_source(path: &str) -> bool {
    path.strip_prefix(UI_ROOT)
        .is_some_and(|relative| relative.starts_with('/') && relative.ends_with(".rs"))
}
