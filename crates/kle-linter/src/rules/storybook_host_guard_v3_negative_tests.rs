use super::{ROOT_FILES, scan};

#[test]
fn p1_opaque_attributes_on_imports_are_rejected() -> syn::Result<()> {
    for (_, source) in ROOT_FILES {
        for attribute in [
            "#[opaque_driver]",
            "#[evil::opaque_driver]",
            "#[cfg_attr(test, opaque_driver)]",
        ] {
            let changed = format!("{source}\n{attribute}\nuse super::TestResult as Imported;");
            let findings = scan("arbitrary.rs", &changed)?;
            assert!(
                findings
                    .iter()
                    .any(|finding| finding.message.contains("opaque attribute")),
                "opaque import attribute passed: {attribute}"
            );
        }
    }
    Ok(())
}

#[test]
fn p1_renderer_font_raster_references_are_rejected() -> syn::Result<()> {
    for (_, source) in ROOT_FILES {
        for extra in [
            "use external::LocalRenderer as Driver;",
            "fn observe() { external::FontBackend::new(); }",
            "fn observe() { external::rasterize(); }",
            "use external::render as Driver;",
            "fn observe() { render::rasterize(); }",
            "type Driver = external::GlyphRaster;",
        ] {
            let findings = scan("arbitrary.rs", &format!("{source}\n{extra}"))?;
            assert!(
                findings
                    .iter()
                    .any(|finding| finding.message.contains("renderer/font/raster reference")),
                "forbidden implementation reference passed: {extra}"
            );
        }
    }
    Ok(())
}

#[test]
fn p2_compound_widget_definitions_are_rejected() -> syn::Result<()> {
    for (_, source) in ROOT_FILES {
        for extra in [
            "struct CommandButton;",
            "enum CommandButton { Pressed }",
            "type CommandButton = ();",
            "trait CommandButton {}",
            "union CommandButton { value: u8 }",
        ] {
            let findings = scan("arbitrary.rs", &format!("{source}\n{extra}"))?;
            assert!(
                findings.iter().any(
                    |finding| finding.message.contains("local widget definition")
                        && finding.message.contains("CommandButton")
                ),
                "compound widget definition passed: {extra}"
            );
        }
    }
    Ok(())
}
