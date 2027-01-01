use super::super::{super::FamilySourceBundle, source::Sources};
use crate::source_closure::fixed_reference::{SdkSourceRoot, fixed_reference_root};
use std::collections::BTreeMap;

pub(super) fn sdk() -> Result<SdkSourceRoot, String> {
    SdkSourceRoot::open(fixed_reference_root()?)
}

pub(super) fn bundle() -> Result<FamilySourceBundle, String> {
    FamilySourceBundle::capture(&sdk()?)
}

pub(super) struct Texts(pub(super) BTreeMap<String, String>);

impl Texts {
    pub(super) fn from_bundle(bundle: &FamilySourceBundle) -> Result<Self, String> {
        bundle.verify(&[])?;
        let files = bundle
            .files
            .iter()
            .map(|file| {
                Ok((
                    file.path.clone(),
                    String::from_utf8(file.bytes.clone()).map_err(|e| e.to_string())?,
                ))
            })
            .collect::<Result<_, String>>()?;
        Ok(Self(files))
    }

    pub(super) fn replace(&mut self, path: &str, old: &str, new: &str) -> Result<(), String> {
        let text = self.0.get_mut(path).ok_or("missing mutation source")?;
        assert_eq!(text.matches(old).count(), 1, "exact mutation population");
        assert_ne!(old, new);
        *text = text.replacen(old, new, 1);
        Ok(())
    }

    pub(super) fn splice(
        &mut self,
        path: &str,
        span: &crate::source_closure::requirement_reference_catalog::model::Span,
        new: &str,
    ) -> Result<(), String> {
        let text = self.0.get_mut(path).ok_or("missing mutation source")?;
        let old = text
            .get(span.start..span.end)
            .ok_or("invalid mutation span")?;
        assert_ne!(old, new);
        text.replace_range(span.start..span.end, new);
        Ok(())
    }
}

impl Sources for Texts {
    fn text(&self, path: &str) -> Result<&str, String> {
        self.0
            .get(path)
            .map(String::as_str)
            .ok_or_else(|| format!("missing test source: {path}"))
    }
}
