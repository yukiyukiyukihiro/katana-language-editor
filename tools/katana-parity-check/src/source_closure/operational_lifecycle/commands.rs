use super::{Command, command};
use crate::source_closure::{
    functional_frame_intake, operational_generic_mapping::bulk_close_candidate,
    operational_input_assembly, operational_profile_capture, operational_provenance_capture,
    requirement_diagnostic, requirement_reference_catalog, source_anchor,
};

pub(super) const FRAME_COMMANDS: &[Command] = &[
    command(
        "validate-functional-frames",
        &["artifact-dir"],
        functional_frame_intake::validate,
    ),
    command(
        "functional-source-binding",
        &["artifact-dir", "operation"],
        functional_frame_intake::bind,
    ),
    command(
        "bind-bulk-close-diagnostic",
        &["artifact-dir", "case", "operation"],
        functional_frame_intake::bind_bulk_close,
    ),
    command(
        "bind-bulk-close-candidate",
        &[
            "artifact-dir",
            "case",
            "input",
            "source-closure",
            "branches",
        ],
        bulk_close_candidate::bind,
    ),
];

pub(super) const SOURCE_COMMANDS: &[Command] = &[
    command(
        "capture-profile",
        &["profile-id", "output-dir", "katana-repo", "run-id"],
        operational_profile_capture::capture_profile,
    ),
    command(
        "capture-provenance",
        &[
            "output-dir",
            "katana-repo",
            "kle-repo",
            "kuc-repo",
            "user-input",
            "generator-schema",
            "source-universe",
            "requirement-source-aliases",
            "run-id",
        ],
        operational_provenance_capture::capture_provenance,
    ),
    command(
        "assemble-input",
        &[
            "output-dir",
            "seed-manifest",
            "seed-path",
            "source-universe",
            "katana-repo",
            "run-id",
        ],
        operational_input_assembly::assemble_input,
    ),
    command(
        "validate-input",
        &["input"],
        operational_input_assembly::validate_input,
    ),
    command(
        "materialize-closure",
        &["input", "katana-repo", "canonical-root"],
        operational_input_assembly::materialize_closure,
    ),
    command(
        "stage-source-closure",
        &["input", "katana-repo"],
        operational_input_assembly::stage_source_closure,
    ),
    command(
        "inspect-canonical-memberships",
        &["input", "katana-repo"],
        operational_input_assembly::inspect_canonical_memberships,
    ),
    command(
        "inspect-source-candidates",
        &["input", "katana-repo"],
        operational_input_assembly::inspect_source_candidates,
    ),
    command(
        "inspect-reviewed-search-mapping",
        &["input", "katana-repo"],
        operational_input_assembly::inspect_reviewed_search_mapping,
    ),
    command(
        "inspect-reviewed-text-edit-mapping",
        &["input", "katana-repo"],
        operational_input_assembly::inspect_reviewed_text_edit_mapping,
    ),
    command(
        "inspect-reviewed-tab-popup-mapping",
        &["input", "katana-repo"],
        operational_input_assembly::inspect_reviewed_tab_popup_mapping,
    ),
    command(
        "inspect-reviewed-mapping-catalog",
        &["input", "katana-repo"],
        operational_input_assembly::inspect_reviewed_mapping_catalog,
    ),
    command(
        "audit-requirement-bindings",
        &["katana-repo", "output"],
        requirement_diagnostic::audit_requirement_bindings,
    ),
    command(
        "emit-source-anchors",
        &["source-closure", "katana-repo", "output"],
        source_anchor::emit,
    ),
    command(
        "validate-source-anchors",
        &["catalog", "source-closure", "katana-repo"],
        source_anchor::validate,
    ),
    command(
        "emit-requirement-references",
        &["source-closure", "anchor-catalog", "katana-repo", "output"],
        requirement_reference_catalog::emit,
    ),
    command(
        "validate-requirement-references",
        &["catalog", "source-closure", "anchor-catalog", "katana-repo"],
        requirement_reference_catalog::validate,
    ),
    Command {
        name: "emit-requirement-memberships",
        accepted_options: None,
        run: requirement_reference_catalog::emit_memberships,
    },
    Command {
        name: "validate-requirement-memberships",
        accepted_options: None,
        run: requirement_reference_catalog::validate_memberships,
    },
];
