use super::super::super::consumer_artifact_intake::files::safe_file;
use super::sha256_hex;
use std::{collections::BTreeMap, fs, path::Path};

pub(super) fn artifact_hashes<'a>(
    root: &Path,
    stages: impl IntoIterator<Item = &'a str>,
    extra: &[&str],
) -> Result<BTreeMap<String, String>, String> {
    let mut paths = std::iter::once("functional-stage-index.json")
        .chain(extra.iter().copied())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for stage in stages {
        for suffix in ["manifest.json", "forwarding.json", "png"] {
            paths.push(format!("{stage}.{suffix}"));
        }
    }
    paths
        .into_iter()
        .map(|name| {
            let path = safe_file(root, &name, "functional source binding input")?;
            let bytes = fs::read(path).map_err(|error| error.to_string())?;
            Ok((name, sha256_hex(&bytes)))
        })
        .collect()
}
