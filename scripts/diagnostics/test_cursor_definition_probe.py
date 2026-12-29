"""Compatibility boundary for cursor definition probe tests."""

import sys
from pathlib import Path


DIRECTORY = Path(__file__).resolve().parent
sys.path.insert(0, str(DIRECTORY))
try:
    from test_cursor_definition_probe_cases import CursorDefinitionTests
finally:
    sys.path.remove(str(DIRECTORY))


if __name__ == "__main__":
    import unittest
    unittest.main()
