#[path = "tests/baseline_fixture.rs"]
mod baseline_fixture;
#[path = "tests/cli.rs"]
mod cli;
#[path = "tests/identity.rs"]
mod identity;
#[path = "tests/input_tamper.rs"]
mod input_tamper;
#[path = "tests/retention.rs"]
mod retention;
#[path = "tests/role_wire.rs"]
mod role_wire;
#[path = "tests/supplemental.rs"]
mod supplemental;
#[path = "tests/tamper.rs"]
mod tamper;

use std::path::Path;

use baseline_fixture::baseline;

use super::super::generation::{build, canonical, write_exclusive};
use super::{generation, input, model::Diagnostic};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact, fixed_reference::SdkSourceRoot,
    operational_cli::CliOptions, source_anchor::generation::CatalogGenerator,
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../katana");

fn reference_root() -> String {
    std::env::var("KATANA_REPO").unwrap_or_else(|_| ROOT.into())
}

fn prepare(directory: &Path) -> Result<(), String> {
    let baseline = baseline()?;
    let value = super::retention::authenticate(&baseline)?;
    let closure: SourceClosureArtifact = serde_json::from_value(
        value
            .get("source_closure")
            .ok_or("baseline source closure missing")?
            .clone(),
    )
    .map_err(|error| error.to_string())?;
    let sdk = SdkSourceRoot::open(Path::new(&reference_root()))?;
    let closure_bytes = closure.publication_bytes()?;
    let anchors =
        CatalogGenerator::catalog_for_authenticated_source(&closure, &closure_bytes, &sdk)?;
    let anchor_bytes = canonical(&anchors)?;
    let references = build(&closure, &closure_bytes, &anchor_bytes, &anchors, &sdk)?;
    for (name, bytes) in [
        ("closure.json", closure_bytes),
        ("anchors.json", anchor_bytes),
        ("references.json", canonical(&references)?),
        ("baseline.json", baseline),
    ] {
        write_exclusive(&directory.join(name), &bytes)?;
    }
    Ok(())
}

fn args(operation: &str, directory: &Path, name: &str) -> Vec<String> {
    let mut args = vec![operation.into(), "--katana-repo".into(), reference_root()];
    for (flag, filename) in [
        ("source-closure", "closure.json"),
        ("anchor-catalog", "anchors.json"),
        ("reference-catalog", "references.json"),
        ("baseline-diagnostic", "baseline.json"),
        (
            if operation == "emit-requirement-memberships" {
                "output"
            } else {
                "catalog"
            },
            name,
        ),
    ] {
        args.extend([
            format!("--{flag}"),
            directory.join(filename).display().to_string(),
        ]);
    }
    args
}

fn expected(directory: &Path) -> Result<Diagnostic, String> {
    let args = args("emit-requirement-memberships", directory, "membership.json");
    let options = CliOptions::parse(&args[1..])?;
    input::check_options(&options, "output")?;
    generation::reconstruct(&options)
}
