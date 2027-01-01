#!/usr/bin/env python3
"""CLI boundary for the read-only Rust definition lookup."""

import argparse
from pathlib import Path

from rust_analyzer_probe_client import *
from rust_analyzer_probe_runner import run


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--rust-source-archive", type=Path,
                        help="authenticate standard-library boundaries against rust-src 1.97.1")
    args = parser.parse_args()
    raise SystemExit(run(args.reference.resolve(strict=True), args.output.resolve(),
                         args.rust_source_archive.resolve(strict=True)
                         if args.rust_source_archive else None))
