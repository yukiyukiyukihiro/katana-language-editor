use super::super::inputs::FamilySourceBundle;
use super::legacy::{ast::Ast, source::VerifiedSourceBytes};

pub(super) trait Sources {
    fn text(&self, path: &str) -> Result<&str, String>;
}

pub(super) struct VerifiedPrograms<'a> {
    bundle: &'a FamilySourceBundle,
    pub(super) legacy: VerifiedSourceBytes,
}

impl<'a> VerifiedPrograms<'a> {
    pub(super) fn new(bundle: &'a FamilySourceBundle) -> Result<Self, String> {
        Ok(Self {
            legacy: bundle.verify(&[])?,
            bundle,
        })
    }
}

impl Sources for VerifiedPrograms<'_> {
    fn text(&self, path: &str) -> Result<&str, String> {
        let files = self
            .bundle
            .files
            .iter()
            .filter(|file| file.path == path)
            .collect::<Vec<_>>();
        let [file] = files.as_slice() else {
            return Err(format!(
                "missing or ambiguous family program source: {path}"
            ));
        };
        std::str::from_utf8(&file.bytes).map_err(|error| error.to_string())
    }
}

pub(super) fn ast<'a>(sources: &'a impl Sources, path: &'a str) -> Result<Ast<'a>, String> {
    Ast::parse(path, sources.text(path)?)
}
