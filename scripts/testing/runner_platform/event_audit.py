"""Passive event inspection and consistency checks, never native admission."""

from .common import InventoryError, digest
from .event_codec import decode_events
from .event_join import join_events
from .event_lifecycle import lifecycle_violations
from .event_obligations import obligation_violations
from .event_records import EventAudit, EventClaimRejected


def inspect_events(inventory, policy, plan, collection, raw: bytes) -> EventAudit:
    envelope = decode_events(raw)
    raw_sha256 = digest(raw)
    try:
        join_events(inventory, policy, plan, collection, envelope)
    except InventoryError as error:
        raise InventoryError(f"{error}; raw_sha256={raw_sha256}") from error
    events = envelope["events"]
    violations = lifecycle_violations(inventory, plan, events)
    violations.extend(obligation_violations(inventory, policy, plan, events))
    return EventAudit(raw_sha256, events, violations)


def validate_events(inventory, policy, plan, collection, raw: bytes) -> None:
    audit = inspect_events(inventory, policy, plan, collection, raw)
    if audit.violations:
        raise EventClaimRejected(audit)
