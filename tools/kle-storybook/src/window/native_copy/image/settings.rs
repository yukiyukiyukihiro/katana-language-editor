use super::super::{CALLER_OPAQUE_TAG, TestResult, snapshot::Snapshot};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ingest {
    image_save_directory: String,
    image_name_format: String,
    create_directory_if_not_exists: bool,
    opaque: [u8; 1],
    show_confirmation_dialog: Confirmation,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Confirmation {
    opaque: bool,
}

#[derive(Serialize)]
pub(super) struct Settings {
    ingest_before: Ingest,
    ingest_after: Ingest,
    opaque_before: (u8, String),
    opaque_after: (u8, String),
}

fn expected() -> Ingest {
    Ingest {
        image_save_directory: "images".to_owned(),
        image_name_format: "fixed".to_owned(),
        create_directory_if_not_exists: true,
        opaque: [1],
        show_confirmation_dialog: Confirmation { opaque: true },
    }
}

pub(super) fn ingest_value() -> TestResult<serde_json::Value> {
    Ok(serde_json::to_value(expected())?)
}

pub(super) fn observe(before: &Snapshot, after: &Snapshot) -> TestResult<Settings> {
    before.assert_owner_unchanged(after);
    let (ingest_before, opaque_before) = read(before)?;
    let (ingest_after, opaque_after) = read(after)?;
    assert_eq!(ingest_before, expected());
    assert_eq!(ingest_after, expected());
    assert_eq!(opaque_before, (CALLER_OPAQUE_TAG, "keep".to_owned()));
    assert_eq!(opaque_after, opaque_before);
    Ok(Settings {
        ingest_before,
        ingest_after,
        opaque_before,
        opaque_after,
    })
}

fn read(snapshot: &Snapshot) -> TestResult<(Ingest, (u8, String))> {
    let settings = &snapshot.settings;
    let ingest = settings.get("ingest").ok_or("missing actual ingest")?;
    let opaque = settings.get("opaque").ok_or("missing actual opaque")?;
    Ok((
        serde_json::from_value(ingest.clone())?,
        serde_json::from_value(opaque.clone())?,
    ))
}
