use super::{
    admission_witness::CaptureWitnessEvidence,
    reviewed_source_ranges::{self, RangePin, ReviewedRange},
};

pub(super) fn capture(witness: &CaptureWitnessEvidence) -> Vec<ReviewedRange> {
    reviewed_source_ranges::capture(witness, RANGES)
}

const ANCHORS: (&str, &str) = (
    "crates/katana-ui/src/views/panels/toc/anchor_ops.rs",
    "sha256:2af8d48e4cbde49f35aaaa3aed7392d14aef5c2448e726377c434d47a87bba78",
);
const STATE: (&str, &str) = (
    "crates/katana-ui/src/state/toc.rs",
    "sha256:4d88a81bd22668e9d5b9ce0a522d3d064047327c3c44889ecc658a8be4a50ddf",
);
const PANEL: (&str, &str) = (
    "crates/katana-ui/src/views/panels/toc/mod.rs",
    "sha256:91c39bbd66b9e348f549a1799f3bad8a942080ebc165acc7be022012bf880b2d",
);
const RENDER: (&str, &str) = (
    "crates/katana-ui/src/views/panels/toc/render.rs",
    "sha256:6856b131eaedc8555dc5da488c78360ae3b2e01613fc27836f6179505da05de6",
);

const RANGES: &[RangePin] = &[
    RangePin {
        role: "toc_active_candidate_route",
        path: ANCHORS.0,
        file_sha256: ANCHORS.1,
        first_line: 5,
        last_line: 31,
        excerpt_sha256: "sha256:2cf5538a8567fad9690e79e84445331078685e057efc5e647df5bc176d5af3bb",
    },
    RangePin {
        role: "toc_selects_current_or_first",
        path: ANCHORS.0,
        file_sha256: ANCHORS.1,
        first_line: 49,
        last_line: 69,
        excerpt_sha256: "sha256:d2abcd36e05176e50cf64f1ff95f4086bdf5db784ab20556357865c1db23665e",
    },
    RangePin {
        role: "toc_anchor_generation_changes",
        path: STATE.0,
        file_sha256: STATE.1,
        first_line: 72,
        last_line: 99,
        excerpt_sha256: "sha256:2d174508528b96774a2bdb90de77246e5b3a9c3878bab41aa9a3391bca2df2d1",
    },
    RangePin {
        role: "toc_stable_candidate_applies",
        path: STATE.0,
        file_sha256: STATE.1,
        first_line: 143,
        last_line: 192,
        excerpt_sha256: "sha256:a6ef5ec9590ba8e430269193b31e9e374e12353b04939b658d409e640526c722",
    },
    RangePin {
        role: "toc_scroll_generation_consumption",
        path: STATE.0,
        file_sha256: STATE.1,
        first_line: 101,
        last_line: 110,
        excerpt_sha256: "sha256:d8cc03b1ef49199e848df82711798d7440b48943471b20d62e5db400f2288550",
    },
    RangePin {
        role: "toc_ui_consumes_scroll_and_builds_context",
        path: PANEL.0,
        file_sha256: PANEL.1,
        first_line: 72,
        last_line: 85,
        excerpt_sha256: "sha256:43d942c1414ccf02f8c965a9374ce8918d7da2e5886f3ff1dfa0d74d3106b52e",
    },
    RangePin {
        role: "toc_matches_active_and_routes_children",
        path: RENDER.0,
        file_sha256: RENDER.1,
        first_line: 15,
        last_line: 31,
        excerpt_sha256: "sha256:2cffd5690c925bcc8da5d39fcd235a38bfeec52f0f0aac2681469f9c8ddbbf84",
    },
    RangePin {
        role: "toc_leaf_scroll_request",
        path: RENDER.0,
        file_sha256: RENDER.1,
        first_line: 58,
        last_line: 58,
        excerpt_sha256: "sha256:ed55d22840159075fadd65cca05f28abbdabd265afcdec53f9ad7da2f5e67319",
    },
    RangePin {
        role: "toc_parent_scroll_request",
        path: RENDER.0,
        file_sha256: RENDER.1,
        first_line: 138,
        last_line: 142,
        excerpt_sha256: "sha256:07f543afccec6d06502a8d6ebed95ca0caf149f63a91fe7f8673f1953c5e2bad",
    },
    RangePin {
        role: "toc_scroll_only_active_and_pending",
        path: RENDER.0,
        file_sha256: RENDER.1,
        first_line: 190,
        last_line: 198,
        excerpt_sha256: "sha256:842a56fa2c68a5c8f6b4cf72cf72a1b4371fded5b4281d2d5fee5602efe5daaf",
    },
];

#[cfg(test)]
mod tests {
    #[test]
    fn fixed_toc_sources_match_pinned_ranges() -> Result<(), String> {
        super::reviewed_source_ranges::verify_fixed_ranges(super::RANGES)
    }
}
