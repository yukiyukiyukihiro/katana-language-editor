"""Regression tests for the immutable authoring-oracle guard fixture."""

import hashlib
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

from .prefixedsupport import normal_entry_fixtures as normal


RELATIVE = 'tools/katana-authoring-oracle/Cargo.lock'


class NormalEntryLockTests(unittest.TestCase):
    def test_guard_uses_pinned_lock_not_current_checkout(self):
        fixture = normal.ModuleFixture(__file__)
        self.addCleanup(fixture.close)
        with patch.object(normal, 'checksum', wraps=normal.checksum) as checked:
            fixture.prepare_guard()
        self.assertNotIn(fixture.root / RELATIVE,
                         [call.args[0] for call in checked.call_args_list])
        fixed = normal.RESOURCES / 'normal-entry-v7' / RELATIVE
        expected = fixture.pins['legacy'][RELATIVE]['sha256']
        self.assertEqual(hashlib.sha256(fixed.read_bytes()).hexdigest(), expected)
        self.assertEqual((fixture.guard_root / RELATIVE).read_bytes(), fixed.read_bytes())

    def test_guard_rejects_tampered_fixed_lock(self):
        with tempfile.TemporaryDirectory() as directory:
            resources = Path(directory).resolve(strict=True) / 'resources'
            shutil.copytree(normal.RESOURCES, resources)
            fixed = resources / 'normal-entry-v7' / RELATIVE
            fixed.write_bytes(fixed.read_bytes() + b'\n')
            with patch.object(normal, 'RESOURCES', resources), \
                    patch.object(normal, 'DATA', resources / 'normal-entry-v4'), \
                    patch.object(normal, 'PINS', resources / 'normal-entry-v6' / 'pins.json'):
                fixture = normal.ModuleFixture(__file__)
                try:
                    with self.assertRaisesRegex(ValueError, 'original legacy fixture changed: ' + RELATIVE):
                        fixture.prepare_guard()
                finally:
                    fixture.close()
