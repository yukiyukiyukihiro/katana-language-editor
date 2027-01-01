"""Shared policy constants for the KUC release validator."""

from __future__ import annotations

import re


DEPENDENCY = "katana-ui-core"
APPROVED_VERSION = "0.11.0"
REQUIRED_FEATURES = frozenset({"egui", "text-raster"})
CRATES_IO_SOURCES = frozenset({
    "registry+https://github.com/rust-lang/crates.io-index",
    "sparse+https://index.crates.io/",
})
CHECKSUM_PATTERN = re.compile(r"^[0-9a-f]{64}$")


class PolicyError(ValueError):
    """Raised when a KUC release dependency violates the approved policy."""
