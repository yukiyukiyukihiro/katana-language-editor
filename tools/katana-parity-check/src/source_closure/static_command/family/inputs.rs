use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::super::source::VerifiedSourceBytes;
use super::{identity::digest, pins};
use crate::source_closure::{
    branch_catalog::ValidatedScopeSourceBytes, fingerprint::sha256_raw_hex,
    fixed_reference::SdkSourceRoot,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FamilyInput {
    pub(super) path: String,
    pub(super) sha256: String,
    pub(super) bytes: Vec<u8>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct FamilySourceBundle {
    pub(super) fixed_revision: String,
    pub(super) files: Vec<FamilyInput>,
}

impl FamilySourceBundle {
    pub(super) fn capture(sdk: &SdkSourceRoot) -> Result<Self, String> {
        Self::capture_with(|path| sdk.read(path))
    }

    pub(super) fn capture_with(
        mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
    ) -> Result<Self, String> {
        let files = pins::all()?
            .into_iter()
            .map(|(path, _)| {
                let bytes = read(path)?;
                Ok(FamilyInput {
                    path: path.into(),
                    sha256: sha256_raw_hex(&bytes),
                    bytes,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let bundle = Self {
            fixed_revision: super::super::pins::REVISION.into(),
            files,
        };
        bundle.verify(&[])?;
        Ok(bundle)
    }

    pub(super) fn verify(
        &self,
        scopes: &[ValidatedScopeSourceBytes<'_>],
    ) -> Result<VerifiedSourceBytes, String> {
        if self.fixed_revision != super::super::pins::REVISION {
            return Err("foreign family revision".into());
        }
        let expected = pins::all()?;
        if self.files.len() != expected.len() {
            return Err("missing or extra family source".into());
        }
        let mut index = BTreeMap::new();
        for (file, (path, hash)) in self.files.iter().zip(expected) {
            verify_file(file, path, hash)?;
            if index.insert(file.path.as_str(), file).is_some() {
                return Err("duplicate family source".into());
            }
        }
        verify_scopes(&index, scopes)?;
        VerifiedSourceBytes::load(|path| {
            index
                .get(path)
                .map(|f| f.bytes.clone())
                .ok_or_else(|| format!("missing legacy source: {path}"))
        })
        .map_err(|error| error.to_string())
    }

    pub(super) fn manifest_digest(&self) -> Result<String, String> {
        let manifest = self
            .files
            .iter()
            .map(|file| (&file.path, &file.sha256))
            .collect::<Vec<_>>();
        digest(&manifest)
    }

    pub(super) fn require_sdk(&self, sdk: &SdkSourceRoot) -> Result<(), String> {
        self.verify(&[])?;
        for file in &self.files {
            if sdk.read(&file.path)? != file.bytes {
                return Err(format!("provided SDK differs: {}", file.path));
            }
        }
        Ok(())
    }
}

fn verify_file(file: &FamilyInput, path: &str, hash: &str) -> Result<(), String> {
    if file.path != path || file.sha256 != hash || sha256_raw_hex(&file.bytes) != hash {
        return Err(format!("family source path/hash/order differs: {path}"));
    }
    std::str::from_utf8(&file.bytes).map_err(|error| error.to_string())?;
    Ok(())
}

fn verify_scopes(
    index: &BTreeMap<&str, &FamilyInput>,
    scopes: &[ValidatedScopeSourceBytes<'_>],
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for &(path, hash, text) in scopes {
        if !seen.insert(path) {
            return Err(format!("duplicate authenticated scope: {path}"));
        }
        if let Some(file) = index.get(path) {
            let prefixed = format!("sha256:{}", file.sha256);
            if hash != prefixed || text.as_bytes() != file.bytes.as_slice() {
                return Err(format!("authenticated scope bytes differ: {path}"));
            }
        }
    }
    Ok(())
}
