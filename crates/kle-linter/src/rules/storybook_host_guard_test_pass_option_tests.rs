use super::{SOURCE, scan};

fn old_option_source() -> String {
    SOURCE
        .replace("PassResults::default()", "None")
        .replace("frame.record(root.show(ui))", "frame = Some(root.show(ui))")
        .replace(
            "frame.finish(output.platform_output.num_completed_passes)?",
            "frame.ok_or(\"root did not show\")?.map_err(|error| format!(\"{error:?}\"))?",
        )
}

#[test]
fn shared_render_rejects_old_option_lifecycle() -> syn::Result<()> {
    let findings = scan("support/render.rs", &old_option_source())?;
    assert!(findings.iter().any(|finding| {
        finding
            .message
            .contains("local widget/renderer/font/raster definition")
            && finding.message.contains("`render`")
    }));
    Ok(())
}

#[test]
fn ordinary_option_driver_remains_allowed() -> syn::Result<()> {
    let source = old_option_source().replace("fn render(", "fn drive(");
    let findings = scan("ordinary_option_driver.rs", &source)?;
    assert!(findings.is_empty(), "ordinary Option driver: {findings:?}");
    Ok(())
}
