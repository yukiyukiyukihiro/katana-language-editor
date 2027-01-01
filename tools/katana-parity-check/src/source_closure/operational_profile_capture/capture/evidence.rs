use super::super::super::operational_cfg::{CfgEdgeRecord, scan_cfg_edges};
use super::super::super::operational_cfg_predicate::{classify_cfg_edges, parse_cfg_values};
use super::super::super::operational_input::EvidenceRef;
use super::super::super::operational_output::capture_bytes;
use super::super::super::operational_process::{command_text, git_files, read_repo_file};
use super::{
    CapturedToolchainRefs, CargoEvidenceRefs, CfgEdgeProbe, ProfileCaptureContext,
    ProfileCapturePaths, RustcEvidenceRefs, SourceTreeCapture,
};

impl ProfileCaptureContext {
    pub(super) fn capture_toolchain_evidence(&mut self) -> Result<CapturedToolchainRefs, String> {
        let rustc = self.capture_rustc_evidence()?;
        let cargo = self.capture_cargo_evidence()?;
        Ok(CapturedToolchainRefs {
            vv: rustc.vv,
            cfg: rustc.cfg,
            cargo_resolution: cargo.resolution,
            lock: cargo.lock,
        })
    }

    fn capture_rustc_evidence(&mut self) -> Result<RustcEvidenceRefs, String> {
        let vv = capture_profile_bytes(
            &self.paths,
            &mut self.evidence,
            "rustc-vv.txt",
            &self.toolchain.vv,
            "rustc -vV",
        )?;
        let cfg = capture_profile_bytes(
            &self.paths,
            &mut self.evidence,
            "rustc-cfg.txt",
            &self.toolchain.cfg,
            "rustc --print cfg",
        )?;
        Ok(RustcEvidenceRefs { vv, cfg })
    }

    fn capture_cargo_evidence(&mut self) -> Result<CargoEvidenceRefs, String> {
        let resolution = capture_profile_bytes(
            &self.paths,
            &mut self.evidence,
            "cargo-resolution.json",
            &self.toolchain.cargo_resolution,
            &command_text("cargo", &self.toolchain.cargo_args),
        )?;
        let source = format!(
            "KatanA/{}",
            self.paths
                .katana_root
                .join("Cargo.lock")
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        );
        let lock = capture_profile_bytes(
            &self.paths,
            &mut self.evidence,
            "Cargo.lock",
            &self.toolchain.lock,
            &source,
        )?;
        Ok(CargoEvidenceRefs { resolution, lock })
    }

    fn capture_bytes(
        &mut self,
        name: &str,
        bytes: &[u8],
        source: &str,
    ) -> Result<EvidenceRef, String> {
        capture_profile_bytes(&self.paths, &mut self.evidence, name, bytes, source)
    }

    pub(super) fn capture_source_tree(&mut self) -> Result<SourceTreeCapture, String> {
        let source_paths = git_files(&self.paths.katana_root, &["*.rs"])?;
        if source_paths.is_empty() {
            return Err("KatanA source tree capture is empty".into());
        }
        let cfg_values = parse_cfg_values(&self.toolchain.cfg)?;
        let mut capture = SourceTreeCapture {
            refs: Vec::new(),
            cfg_edges: Vec::new(),
        };
        for source_path in source_paths {
            let bytes = read_repo_file(&self.paths.katana_root, &source_path)?;
            let source_ref = self.capture_source_file(&source_path, &bytes)?;
            capture.refs.push(source_ref);
            capture
                .cfg_edges
                .extend(scan_cfg_edges(&source_path, &bytes, &cfg_values)?);
        }
        if capture.cfg_edges.is_empty() {
            return Err("KatanA source tree contains no cfg edges to classify".into());
        }
        Ok(capture)
    }

    fn capture_source_file(
        &mut self,
        source_path: &str,
        bytes: &[u8],
    ) -> Result<EvidenceRef, String> {
        self.capture_bytes(
            &format!("source-tree/{source_path}"),
            bytes,
            &format!("KatanA/{source_path}"),
        )
    }

    pub(super) fn capture_cfg_edge_probe(
        &mut self,
        cfg_edges: &[CfgEdgeRecord],
    ) -> Result<CfgEdgeProbe, String> {
        let (active_edge_ids, inactive_cfg_edges) = classify_cfg_edges(cfg_edges);
        let cfg_probe_bytes = cfg_edges
            .iter()
            .map(CfgEdgeRecord::as_line)
            .collect::<String>()
            .into_bytes();
        let reference = self.capture_bytes(
            "cfg-edge-probe.txt",
            &cfg_probe_bytes,
            &format!(
                "katana-parity-check source-closure capture-profile --profile-id {}",
                self.paths.id
            ),
        )?;
        Ok(CfgEdgeProbe {
            active_edge_ids,
            inactive_cfg_edges,
            reference,
        })
    }
}

fn capture_profile_bytes(
    paths: &ProfileCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
    name: &str,
    bytes: &[u8],
    source: &str,
) -> Result<EvidenceRef, String> {
    capture_bytes(
        &paths.stage_root,
        &format!("profiles/{}/raw/{name}", paths.id),
        bytes,
        &paths.run_id,
        &paths.id,
        source,
        evidence,
    )
}
