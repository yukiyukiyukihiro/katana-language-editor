use super::super::super::consumer_artifact_intake::files::{read_json, safe_file};
use super::super::super::fingerprint::sha256_hex;
use super::super::model::{FORWARDING, Forwarding, Host, Manifest};
use super::Intake;
use std::{fs, path::Path};

impl Intake<'_> {
    pub(in crate::source_closure::functional_frame_intake) fn read_frame(
        &mut self,
        id: &str,
        dimensions: (u32, u32),
    ) -> Result<Forwarding, String> {
        let manifest: Manifest =
            read_json(self.root, &format!("{id}.manifest.json"), "KUC manifest")?;
        let forwarding: Forwarding = read_json(
            self.root,
            &format!("{id}.forwarding.json"),
            "functional forwarding",
        )?;
        Self::validate_manifest(&manifest, dimensions, id, &forwarding)?;
        let png = Self::validate_png(self.root, id, &manifest, &forwarding)?;
        let pixel_hash = super::png::decode(&png, (manifest.width, manifest.height), id)?;
        if pixel_hash != manifest.pixel_hash {
            return Err(format!("functional PNG pixel hash mismatch: {id}"));
        }
        Self::validate_forwarding(self, id, &forwarding)?;
        Ok(forwarding)
    }

    fn validate_manifest(
        manifest: &Manifest,
        dimensions: (u32, u32),
        id: &str,
        forwarding: &Forwarding,
    ) -> Result<(), String> {
        let expected_png = format!("{id}.png");
        let recorded_png = manifest
            .png_path
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or_default();
        if manifest.width == 0
            || manifest.height == 0
            || (manifest.width, manifest.height) != dimensions
            || manifest.png_path.is_empty()
            || recorded_png != expected_png
        {
            return Err(format!("functional frame manifest mismatch: {id}"));
        }
        Self::validate_manifest_hashes(manifest, forwarding)
    }

    fn validate_manifest_hashes(
        manifest: &Manifest,
        forwarding: &Forwarding,
    ) -> Result<(), String> {
        for hash in [
            &manifest.root_record_hash,
            &manifest.pixel_hash,
            &manifest.png_sha256,
            &forwarding.accessibility_snapshot_hash,
        ] {
            Intake::hash(hash)?;
        }
        Ok(())
    }

    fn validate_png(
        root: &Path,
        id: &str,
        manifest: &Manifest,
        forwarding: &Forwarding,
    ) -> Result<Vec<u8>, String> {
        let png = safe_file(root, &format!("{id}.png"), "functional PNG")?;
        let bytes =
            fs::read(png).map_err(|error| format!("functional PNG cannot be read: {error}"))?;
        let actual = sha256_hex(&bytes).trim_start_matches("sha256:").to_owned();
        if bytes.is_empty()
            || actual != manifest.png_sha256
            || forwarding.png_sha256 != manifest.png_sha256
            || forwarding.pixel_hash != manifest.pixel_hash
            || forwarding.root_record_hash != manifest.root_record_hash
        {
            return Err(format!("functional frame integrity mismatch: {id}"));
        }
        Ok(bytes)
    }

    fn validate_forwarding(
        intake: &mut Intake<'_>,
        id: &str,
        forwarding: &Forwarding,
    ) -> Result<(), String> {
        if forwarding.schema != FORWARDING
            || forwarding.stage_id != id
            || forwarding.pass_receipts.is_empty()
        {
            return Err(format!("invalid forwarding header or empty receipts: {id}"));
        }
        Self::validate_host(&forwarding.host.before)?;
        Self::validate_host(&forwarding.host.after)?;
        let last = forwarding.pass_receipts.len() - 1;
        for (index, receipt) in forwarding.pass_receipts.iter().enumerate() {
            intake.validate_receipt(receipt, index == last, forwarding)?;
        }
        Ok(())
    }

    fn validate_host(host: &Host) -> Result<(), String> {
        match host {
            Host::Text {
                path,
                text,
                selection_anchor,
                selection_focus,
                search,
                ..
            } => {
                if path.is_empty()
                    || *selection_anchor > text.len()
                    || *selection_focus > text.len()
                    || !text.is_char_boundary(*selection_anchor)
                    || !text.is_char_boundary(*selection_focus)
                {
                    return Err("invalid logical text host state".into());
                }
                super::search::validate(search.as_deref(), text)
            }
            Host::Unloaded { path, .. } if path.is_empty() => {
                Err("empty unloaded host path".into())
            }
            Host::InvalidRaw { index, len, .. } if index < len => {
                Err("invalid raw host index is in bounds".into())
            }
            _ => Ok(()),
        }
    }
}
