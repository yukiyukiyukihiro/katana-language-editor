"""Immutable passive diagnostics, never execution receipts."""

from collections.abc import Mapping
from dataclasses import dataclass
from types import MappingProxyType

from .common import InventoryError


def freeze(value: object) -> object:
    if isinstance(value, Mapping):
        return MappingProxyType({key: freeze(item) for key, item in value.items()})
    if isinstance(value, (list, tuple)):
        return tuple(freeze(item) for item in value)
    if value is None or type(value) in (str, int, bool, float):
        return value
    raise InventoryError("unsupported mutable event record value")


@dataclass(frozen=True, slots=True)
class Violation:
    code: str
    event_seqs: tuple[int, ...] = ()
    source_ids: tuple[str, ...] = ()

    def __post_init__(self):
        object.__setattr__(self, "event_seqs", tuple(self.event_seqs))
        object.__setattr__(self, "source_ids", tuple(self.source_ids))


@dataclass(frozen=True, slots=True)
class EventAudit:
    raw_sha256: str
    events: tuple[Mapping[str, object], ...]
    violations: tuple[Violation, ...]

    def __post_init__(self):
        object.__setattr__(self, "events", tuple(freeze(event) for event in self.events))
        object.__setattr__(self, "violations", tuple(self.violations))


class EventClaimRejected(InventoryError):
    def __init__(self, audit: EventAudit):
        self.audit = audit
        codes = ",".join(sorted({item.code for item in audit.violations}))
        super().__init__(f"event claim rejected: {codes}; raw_sha256={audit.raw_sha256}")
