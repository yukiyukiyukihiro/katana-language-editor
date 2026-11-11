#!/usr/bin/env python3
"""Fixed public checkout provenance step, no arguments or clipboard access."""

from pathlib import Path
import sys

from d2_native.contract import require
from d2_native.provenance import emit


def main():
    require(len(sys.argv) == 1, "checkout-provenance accepts no arguments")
    emit(Path(__file__).resolve().parents[2])


if __name__ == "__main__":
    main()
