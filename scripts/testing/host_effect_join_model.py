"""Immutable records retained while joining authenticated host-effect archives."""

from collections.abc import Mapping
from dataclasses import dataclass


@dataclass(frozen=True, slots=True)
class DiagnosticArchive:
    """In-process diagnostic record, not a publication or execution token."""

    repository: str
    workflow: str
    workflow_id: int
    run_id: int
    run_attempt: int
    candidate_sha: str
    runner_profile: str
    runner: str
    job_id: int
    artifact_name: str
    artifact_id: int
    artifact_digest: str
    leaf_id: str
    source_candidate_fingerprint: str
    source_closure_sha256: str
    mapping_sha256: str
    files: Mapping[str, bytes]

    @property
    def profile_id(self) -> str:
        return self.runner
