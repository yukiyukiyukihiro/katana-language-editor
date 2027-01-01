use super::super::{
    declarations,
    model::{Candidate, ImplContext, SyntaxEvidence},
    source_text::SourceText,
};
use crate::source_closure::fingerprint::sha256_hex;

#[path = "prefix_support.rs"]
mod support;

const SOURCE: &str = r##"#![doc = "日本語⭐️"]
const LABEL: &str = "日本語⭐️";
/* 日本語⭐️ */ mod nested {
    trait Ops<T> { fn run(&self); }
    impl<T> Ops<T> for Remote<T> where T: Copy {
        fn run(&self) { fn inside() {} }
    }
    impl<T> !a::Marker<T> for Remote<T> where T: Copy {
        fn negative(&self) {}
    }
}
"##;

#[test]
fn bom_and_parsed_shebang_offsets_preserve_all_original_evidence() -> Result<(), String> {
    for prefix in [
        "",
        "\u{feff}",
        "#!/usr/bin/env rust-script\n",
        "#!/usr/bin/env rust-script\r\n",
        "\u{feff}#!/usr/bin/env rust-script\n",
        "\u{feff}#!/usr/bin/env rust-script\r\n",
        "\u{feff}#!/usr/bin/env rust-script 日本語⭐️\r\n",
    ] {
        support::check_prefix(prefix, SOURCE)?;
        support::check_prefix(prefix, &SOURCE.replace('\n', "\r\n"))?;
    }
    Ok(())
}
#[test]
fn inner_attributes_with_shebang_like_spacing_are_not_stripped() -> Result<(), String> {
    let source = SOURCE.replacen("#![", "#! /* 日本語⭐️ */ [", 1);
    for prefix in ["", "\u{feff}", "#!/usr/bin/env rust-script\n"] {
        support::check_prefix(prefix, &source)?;
    }
    Ok(())
}

#[test]
fn prefix_only_rust_files_remain_valid_without_declarations() -> Result<(), String> {
    for source in [
        "\u{feff}",
        "#!/usr/bin/env rust-script",
        "\u{feff}#!/usr/bin/env rust-script\r\n",
    ] {
        assert!(
            declarations::collect("file.rs", source, &sha256_hex(source.as_bytes()))?.is_empty()
        );
    }
    Ok(())
}

#[test]
fn original_evidence_rejects_out_of_bounds_and_non_utf8_boundaries() -> Result<(), String> {
    let syntax = syn::parse_file("").map_err(|error| error.to_string())?;
    let ident = syn::parse_str::<syn::Ident>("abc").map_err(|error| error.to_string())?;
    for original in ["x", "éé"] {
        let source = SourceText::new(original, &syntax)?;
        assert!(source.evidence(ident.span()).is_err());
    }
    let syntax = syn::parse_file("#!x").map_err(|error| error.to_string())?;
    assert!(SourceText::new("x", &syntax).is_err());
    assert!(SourceText::new("éé", &syntax).is_err());
    Ok(())
}
