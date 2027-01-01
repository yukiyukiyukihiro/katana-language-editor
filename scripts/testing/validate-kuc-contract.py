"""Candidate installed path: scripts/release/validate-kuc-contract.py."""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts/testing'))
from release_kuc_adapter import main

if __name__ == '__main__':
    raise SystemExit(main())
