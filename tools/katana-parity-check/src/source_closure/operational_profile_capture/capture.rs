use std::{
    fs,
    path::{Path, PathBuf},
};

use super::super::operational_cfg::CfgEdgeRecord;
use super::super::operational_cli::{CliOptions, PROFILE_SOURCE_PREFIX};
use super::super::operational_input::{EvidenceRef, InactiveCfgEdge, ProfileProbeInput};
use super::super::operational_output::{write_canonical_json, write_checksums};
use super::super::operational_paths::{canonical_dir, staging_root, validate_profile_id};

mod evidence;
mod toolchain;

pub(super) fn capture_profile(options: &CliOptions) -> Result<(), String> {
    let mut context = ProfileCaptureContext::prepare(options)?;
    let artifacts = context.capture_artifacts()?;
    context.write(artifacts)
}

struct ProfileCaptureContext {
    paths: ProfileCapturePaths,
    toolchain: CapturedToolchain,
    evidence: Vec<EvidenceRef>,
}

struct ProfileCapturePaths {
    id: String,
    run_id: String,
    katana_root: PathBuf,
    profile_dir: PathBuf,
    stage_root: PathBuf,
    stage_profile_dir: PathBuf,
}

struct CapturedToolchain {
    host: String,
    vv: Vec<u8>,
    cfg: Vec<u8>,
    cargo_args: Vec<String>,
    cargo_resolution: Vec<u8>,
    lock: Vec<u8>,
}

struct CapturedToolchainRefs {
    vv: EvidenceRef,
    cfg: EvidenceRef,
    cargo_resolution: EvidenceRef,
    lock: EvidenceRef,
}

struct RustcEvidenceRefs {
    vv: EvidenceRef,
    cfg: EvidenceRef,
}

struct CargoEvidenceRefs {
    resolution: EvidenceRef,
    lock: EvidenceRef,
}

struct SourceTreeCapture {
    refs: Vec<EvidenceRef>,
    cfg_edges: Vec<CfgEdgeRecord>,
}

struct CfgEdgeProbe {
    active_edge_ids: Vec<String>,
    inactive_cfg_edges: Vec<InactiveCfgEdge>,
    reference: EvidenceRef,
}

struct ProfileCaptureArtifacts {
    toolchain_refs: CapturedToolchainRefs,
    source_tree: SourceTreeCapture,
    cfg_edge_probe: CfgEdgeProbe,
}

impl ProfileCaptureContext {
    fn prepare(options: &CliOptions) -> Result<Self, String> {
        let paths = ProfileCapturePaths::from_options(options)?;
        let toolchain = CapturedToolchain::capture(&paths)?;
        Ok(Self {
            paths,
            toolchain,
            evidence: Vec::new(),
        })
    }

    fn capture_artifacts(&mut self) -> Result<ProfileCaptureArtifacts, String> {
        let toolchain_refs = self.capture_toolchain_evidence()?;
        let source_tree = self.capture_source_tree()?;
        let cfg_edge_probe = self.capture_cfg_edge_probe(&source_tree.cfg_edges)?;
        Ok(ProfileCaptureArtifacts {
            toolchain_refs,
            source_tree,
            cfg_edge_probe,
        })
    }

    fn write(self, artifacts: ProfileCaptureArtifacts) -> Result<(), String> {
        self.write_probe(&artifacts)?;
        self.write_checksums()?;
        self.finalize()
    }

    fn write_probe(&self, artifacts: &ProfileCaptureArtifacts) -> Result<(), String> {
        let mut probe = ProfileProbeInput {
            id: self.paths.id.clone(),
            runner_label: self.paths.id.clone(),
            katana_revision: super::super::operational_input::FIXED_KATANA_REVISION.into(),
            fingerprint: String::new(),
            rustc_host_triple: self.toolchain.host.clone(),
            rustc_vv_raw: artifacts.toolchain_refs.vv.clone(),
            rustc_cfg_raw: artifacts.toolchain_refs.cfg.clone(),
            cargo_resolution_raw: artifacts.toolchain_refs.cargo_resolution.clone(),
            cargo_lock_raw: artifacts.toolchain_refs.lock.clone(),
            source_tree_fingerprint: EvidenceRef::profile_tree_fingerprint(
                &self.paths.id,
                &artifacts.source_tree.refs,
            ),
            source_tree: artifacts.source_tree.refs.clone(),
            active_edge_ids: artifacts.cfg_edge_probe.active_edge_ids.clone(),
            inactive_cfg_edges: artifacts.cfg_edge_probe.inactive_cfg_edges.clone(),
            cfg_edge_probe: artifacts.cfg_edge_probe.reference.clone(),
        };
        probe.fingerprint = probe.identity_fingerprint();
        write_canonical_json(&self.paths.stage_profile_dir.join("probe.json"), &probe)?;
        Ok(())
    }

    fn write_checksums(&self) -> Result<(), String> {
        write_checksums(
            &self.paths.stage_profile_dir.join("checksums.json"),
            &self.paths.id,
            &self.evidence,
        )
    }

    fn finalize(self) -> Result<(), String> {
        fs::create_dir_all(self.paths.profile_dir.parent().unwrap_or(Path::new(".")))
            .map_err(|error| format!("failed to create profile output directory: {error}"))?;
        fs::rename(&self.paths.stage_profile_dir, &self.paths.profile_dir)
            .map_err(|error| format!("failed to finalize immutable profile output: {error}"))?;
        Ok(())
    }
}

impl ProfileCapturePaths {
    fn from_options(options: &CliOptions) -> Result<Self, String> {
        let id = options.one("profile-id")?;
        validate_profile_id(id)?;
        let output_root = options.one("output-dir")?;
        let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
        let run_id = super::super::operational_paths::capture_run_id(options)?;
        let output_root = staging_root(output_root, options)?;
        let profile_dir = output_root.join(PROFILE_SOURCE_PREFIX).join(id);
        if profile_dir.exists() {
            return Err(format!(
                "profile output already exists and is immutable: {}",
                profile_dir.display()
            ));
        }
        let stage_root = output_root
            .join(".staging")
            .join(format!("profile-{run_id}-{id}"));
        let stage_profile_dir = stage_root.join(PROFILE_SOURCE_PREFIX).join(id);
        fs::create_dir_all(&stage_profile_dir)
            .map_err(|error| format!("failed to create profile staging directory: {error}"))?;
        Ok(Self {
            id: id.to_string(),
            run_id,
            katana_root,
            profile_dir,
            stage_root,
            stage_profile_dir,
        })
    }
}
