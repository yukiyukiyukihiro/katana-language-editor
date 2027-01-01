use std::fs;

use super::super::super::operational_paths::verify_katana_revision;
use super::super::super::operational_process::{
    cargo_metadata_args, run_command, rustc_host, verify_native_profile,
};
use super::{CapturedToolchain, ProfileCapturePaths};

impl CapturedToolchain {
    pub(super) fn capture(paths: &ProfileCapturePaths) -> Result<Self, String> {
        verify_katana_revision(&paths.katana_root)?;
        let vv = run_command("rustc", &["-vV"], None)?;
        let host = rustc_host(&vv)?;
        verify_native_profile(&paths.id, &host, &[])?;
        let cfg = run_command("rustc", &["--print", "cfg"], None)?;
        verify_native_profile(&paths.id, &host, &cfg)?;
        let cargo_args = cargo_metadata_args(&paths.katana_root);
        let cargo_resolution = run_command("cargo", &cargo_args, None)?;
        let lock = fs::read(paths.katana_root.join("Cargo.lock"))
            .map_err(|error| format!("failed to read KatanA Cargo.lock: {error}"))?;
        Ok(Self {
            host,
            vv,
            cfg,
            cargo_args,
            cargo_resolution,
            lock,
        })
    }
}
