use super::admission_witness::CaptureWitnessEvidence;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewedRange {
    pub(super) role: String,
    pub(super) path: String,
    pub(super) file_sha256: String,
    pub(super) first_line: usize,
    pub(super) last_line: usize,
    pub(super) excerpt_sha256: String,
}

struct RangePin {
    role: &'static str,
    path: &'static str,
    file_sha256: &'static str,
    first_line: usize,
    last_line: usize,
    excerpt_sha256: &'static str,
}

const RANGES: &[RangePin] = &[
    RangePin {
        role: "active_document_fields",
        path: "crates/katana-ui/src/state/document.rs",
        file_sha256: "sha256:5034f63efa9d46f9a4837416d8029f5413fcb15b9260ae0c5110d6955ad1e37b",
        first_line: 83,
        last_line: 86,
        excerpt_sha256: "sha256:2ff5d9872237a2952679624f13689f9949181d23426d0c80120b52309198aae0",
    },
    RangePin {
        role: "document_type_import",
        path: "crates/katana-ui/src/app_state.rs",
        file_sha256: "sha256:73e4ac553005116cd83b8f68577c8afd285a9cbf62bc3271f38a471826784541",
        first_line: 17,
        last_line: 17,
        excerpt_sha256: "sha256:878b2450944f985787a8b1890a66055a9dedc3a5d68c3c3a40faf1a43f436308",
    },
    RangePin {
        role: "active_document_dirty_projection",
        path: "crates/katana-ui/src/app_state.rs",
        file_sha256: "sha256:73e4ac553005116cd83b8f68577c8afd285a9cbf62bc3271f38a471826784541",
        first_line: 90,
        last_line: 98,
        excerpt_sha256: "sha256:1d08fd4399b79bde81a24fc0630eebd940db801fea3badacd133f333515fc739",
    },
    RangePin {
        role: "host_owned_document_state",
        path: "crates/katana-core/src/document.rs",
        file_sha256: "sha256:9989d62a55f3149140a0faa5b9df8ca3618d6c90745c7769f5580e4484d6404c",
        first_line: 5,
        last_line: 9,
        excerpt_sha256: "sha256:b9a5c47a22d0f34abf3ace6a39afbf4a78ab8ceb62126e425ecb2853b56cf1bc",
    },
    RangePin {
        role: "document_update_save_clear",
        path: "crates/katana-core/src/document.rs",
        file_sha256: "sha256:9989d62a55f3149140a0faa5b9df8ca3618d6c90745c7769f5580e4484d6404c",
        first_line: 67,
        last_line: 89,
        excerpt_sha256: "sha256:f4527f552d088ac4a0b197e89a459f753290afb9f1630d76cd395721c090c474",
    },
    RangePin {
        role: "main_panels_reads_and_forwards_dirty",
        path: "crates/katana-ui/src/views/app_frame/ui.rs",
        file_sha256: "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1",
        first_line: 32,
        last_line: 41,
        excerpt_sha256: "sha256:18bcbf8b91e2f6e218aa0f81bd03dbd68f5b559614706b274c09d93fd4cdc73e",
    },
    RangePin {
        role: "status_receives_dirty",
        path: "crates/katana-ui/src/views/app_frame/ui.rs",
        file_sha256: "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1",
        first_line: 58,
        last_line: 70,
        excerpt_sha256: "sha256:9b68fccd46bfded1f7f7aa5e82d9d5e982f6c89b522c50e689d86ca9f1502859",
    },
    RangePin {
        role: "status_dirty_dot_branch",
        path: "crates/katana-ui/src/views/top_bar/status_bar.rs",
        file_sha256: "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496",
        first_line: 105,
        last_line: 115,
        excerpt_sha256: "sha256:e38d4ef670dbcfdadc2295d4e793045e0eff0d0bc14d843023247b9a61c60ffd",
    },
];

pub(super) fn capture(witness: &CaptureWitnessEvidence) -> Vec<ReviewedRange> {
    let CaptureWitnessEvidence::Captured { witness } = witness else {
        return Vec::new();
    };
    let tree = &witness.input.root.evidence.katana_tree;
    if !RANGES.iter().all(|pin| {
        tree.iter()
            .any(|file| file.source_path == pin.path && file.evidence.sha256 == pin.file_sha256)
    }) {
        return Vec::new();
    }
    RANGES.iter().map(ReviewedRange::from).collect()
}

impl From<&RangePin> for ReviewedRange {
    fn from(pin: &RangePin) -> Self {
        Self {
            role: pin.role.into(),
            path: pin.path.into(),
            file_sha256: pin.file_sha256.into(),
            first_line: pin.first_line,
            last_line: pin.last_line,
            excerpt_sha256: pin.excerpt_sha256.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_closure::{fingerprint::sha256_hex, fixed_reference::SdkSourceRoot};

    #[test]
    fn fixed_dirty_status_ranges_match_git_blobs() -> Result<(), String> {
        let root = crate::source_closure::fixed_reference::fixed_reference_root()?;
        let sdk = SdkSourceRoot::open(root)?;
        for pin in RANGES {
            let source =
                String::from_utf8(sdk.read(pin.path)?).map_err(|error| error.to_string())?;
            assert_eq!(sha256_hex(source.as_bytes()), pin.file_sha256);
            let excerpt = source
                .split_inclusive('\n')
                .skip(pin.first_line - 1)
                .take(pin.last_line - pin.first_line + 1)
                .collect::<String>();
            assert_eq!(
                sha256_hex(excerpt.as_bytes()),
                pin.excerpt_sha256,
                "{}",
                pin.role
            );
        }
        Ok(())
    }
}
