use super::super::super::{pins, source::VerifiedSourceBytes};
use crate::source_closure::fixed_reference::{SdkSourceRoot, fixed_reference_root};

pub(super) fn sdk() -> Result<SdkSourceRoot, String> {
    SdkSourceRoot::open(fixed_reference_root()?)
}

pub(super) fn fixed() -> Result<VerifiedSourceBytes, String> {
    let sdk = sdk()?;
    VerifiedSourceBytes::load(|path| sdk.read(path)).map_err(|error| error.to_string())
}

pub(super) fn collect(
    fixed: &VerifiedSourceBytes,
    file: &str,
) -> Result<Vec<super::super::model::CommandEligibility>, String> {
    let inventory =
        super::super::super::registration::derive_text(fixed.text(pins::INVENTORY)?, |path| {
            if path == pins::FILE_COMMANDS {
                Ok(file.to_owned())
            } else {
                fixed.text(path).map(str::to_owned)
            }
        })?;
    super::super::registration::collect(
        file,
        super::super::super::registration::file_commands(&inventory)?,
    )
}

pub(super) fn change(text: &str, old: &str, new: &str) -> Result<String, String> {
    if text.matches(old).count() != 1 || old == new {
        return Err("mutation must replace exactly one non-noop site".into());
    }
    Ok(text.replacen(old, new, 1))
}

pub(super) fn replace_site(
    text: &str,
    site: &super::super::super::model::FixedAstSite,
    replacement: &str,
) -> Result<String, String> {
    let raw = text
        .get(site.bytes.start..site.bytes.end)
        .ok_or("bad mutation range")?;
    if raw == replacement {
        return Err("mutation is a noop".into());
    }
    let mut result = text.to_owned();
    result.replace_range(site.bytes.start..site.bytes.end, replacement);
    Ok(result)
}
