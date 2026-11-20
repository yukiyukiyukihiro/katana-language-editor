"""Parent-only type of the completed native collection diagnostic."""

from typing import Literal, TypedDict


class CollectionRecord(TypedDict):
    schema_version: int
    kind: Literal["collection"]
    collection_only: Literal[True]
    cross_os_complete: Literal[False]
    host_os: str
    python: str
    inventory_digest: str
    policy_digest: str
    plan_digest: str
    source_before: str
    source_after: str
    candidates: list[dict[str, object]]
    collected_source_ids: list[str]
    foreign_assignments: list[list[str]]
    children: list[dict[str, object]]
