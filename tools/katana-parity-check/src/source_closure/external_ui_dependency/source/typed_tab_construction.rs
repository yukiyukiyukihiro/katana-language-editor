use syn::spanned::Spanned;

use super::super::{RegistrySyntaxFact, lock::LockPackage};
use super::{archive, semantic::tab_filter::tab_constructor};
use crate::source_closure::{
    fingerprint::sha256_hex, requirement_reference_catalog::source_text::SourceText,
    source_anchor::typed_context,
};

const BUILDER: &str = "src/widgets/text_edit/builder.rs";

pub(in crate::source_closure::external_ui_dependency) fn capture_tab_filter(
    archive_bytes: &[u8],
    package: &LockPackage,
) -> Result<Option<RegistrySyntaxFact>, String> {
    let sources = archive::rust_sources_from_archive(archive_bytes, package)?;
    let Some((_, source)) = sources.iter().find(|(path, _)| path.as_str() == BUILDER) else {
        return Ok(None);
    };
    capture_source(source)
}

fn capture_source(bytes: &[u8]) -> Result<Option<RegistrySyntaxFact>, String> {
    let source = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let syntax = syn::parse_file(source).map_err(|error| error.to_string())?;
    let Some(constructor) = tab_constructor(&syntax) else {
        return Ok(None);
    };
    let evidence = SourceText::new(source, &syntax)?.evidence(constructor.span())?;
    let anchors = typed_context::collect(source)?;
    let mut matching = anchors.into_iter().filter(|anchor| {
        anchor.kind == "struct_construction"
            && anchor.name == "EventFilter"
            && anchor.syntax.span == evidence.span
            && anchor.syntax.sha256 == evidence.sha256
    });
    let anchor = matching
        .next()
        .ok_or("fixed egui tab construction lacks a typed anchor")?;
    if matching.next().is_some() {
        return Err("fixed egui tab construction has ambiguous typed anchors".into());
    }
    Ok(Some(RegistrySyntaxFact {
        path: format!("egui/{BUILDER}"),
        file_sha256: sha256_hex(bytes),
        anchor,
    }))
}

#[cfg(test)]
mod tests {
    use super::capture_source;

    #[test]
    fn tab_construction_is_the_fixed_method_initializer() -> Result<(), String> {
        let source = "impl TextEdit {
            pub fn multiline() -> Self {
                Self { event_filter: EventFilter { tab: false } }
            }
        }";
        let fact = capture_source(source.as_bytes())?.ok_or("missing tab construction")?;
        assert_eq!(fact.anchor.kind, "struct_construction");
        assert_eq!(fact.anchor.syntax.raw, "EventFilter { tab: false }");
        assert!(capture_source(source.replace("tab: false", "tab: true").as_bytes())?.is_none());
        Ok(())
    }
}
