use super::{SOURCES, SdkSourceRoot, bulk_close_outer, verify_catalog_sources};

#[test]
fn reviewed_catalog_rejects_missing_or_altered_outer_source() -> Result<(), String> {
    let fixed = fixed_sources()?;
    let mut sources: Vec<_> = fixed
        .iter()
        .map(|(path, sha, text)| (*path, *sha, text.as_str()))
        .collect();
    verify_catalog_sources(&sources)?;

    let action = bulk_close_outer::ACTION;
    let original = sources.pop().ok_or("missing fixed outer source")?;
    assert_eq!(original.0, action);
    assert_eq!(
        verify_catalog_sources(&sources),
        Err(format!("reviewed source is missing: {action}"))
    );

    sources.push((action, original.1, "fn tampered() {}"));
    assert_eq!(
        verify_catalog_sources(&sources),
        Err(format!("reviewed source differs: {action}"))
    );
    Ok(())
}

type FixedSource = (&'static str, &'static str, String);

fn fixed_sources() -> Result<Vec<FixedSource>, String> {
    let sdk = SdkSourceRoot::open_default()?;
    SOURCES
        .iter()
        .chain(bulk_close_outer::OUTER)
        .map(|pin| {
            let bytes = sdk.read(pin.path)?;
            let text = String::from_utf8(bytes).map_err(|error| error.to_string())?;
            Ok((pin.path, pin.sha256, text))
        })
        .collect()
}
