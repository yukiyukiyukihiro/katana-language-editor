"""Compatibility boundary for parity-run tests."""

import sys
from pathlib import Path


DIRECTORY = Path(__file__).resolve().parent
sys.path.insert(0, str(DIRECTORY))
try:
    from test_parity_run_cases import ParityRunTests
finally:
    sys.path.remove(str(DIRECTORY))


if __name__ == "__main__":
    import unittest
    unittest.main()
