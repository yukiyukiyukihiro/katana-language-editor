"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import importlib
import importlib.util
import marshal
import struct
import os
from pathlib import Path
import unittest
from unittest.mock import patch

from .prefixedsupport.resolver_case_inputs import prepare, scratch, create_file


G = M = F = A = IO = POST = SOURCE = BASE = None


class ResolverCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        global G, M, F, A, IO, POST, SOURCE, BASE
        G, M, F, A, IO, POST, SOURCE, BASE = prepare(cls, __file__)

    def setUp(self):
        self.fixture.configure_case(self)


class Files(ResolverCase):
    def setUp(self):
        super().setUp()
        self.path = scratch(self, BASE)

    file = create_file


class OwnedHelperTests(Files):
    def setUp(self):
        super().setUp()
        self.frame = self.path / 'frame'
        self.controller = self.frame / 'controller'
        self.controller.mkdir(parents=True)
        self.helper = self.controller / 'owned_control.py'
        self.helper.write_bytes((self.fixture.controllers / 'owned_control.py').read_bytes())
        bad = Path(importlib.util.cache_from_source(str(self.helper)))
        bad.parent.mkdir()
        bad.write_bytes(importlib.util.MAGIC_NUMBER + struct.pack('<I', 1) + b'X' * 8
                        + marshal.dumps(compile('raise AssertionError("OWNED BAD PYC")', str(self.helper), 'exec')))
        self.p = patch.object(G, 'FRAME', self.frame)
        self.p.start()
        self.addCleanup(self.p.stop)

    def test_F1_actual_owned_helper_raw_ignores_bad_cache(self):
        owned = G.owned_module()
        self.assertEqual(owned.HELPER_SECONDS, 1.0)
        self.assertEqual(owned.COMPLETION_SECONDS, 610.0)

    def test_F1_owned_helper_changed_rejected_before_exec(self):
        self.helper.write_bytes(b'raise AssertionError("UNAUTHENTICATED OWNED")\n')
        with self.assertRaises(ValueError):
            G.owned_module()

    def test_F2_old_helper_stop_targets_only_original_timeout(self):
        owned = G.owned_module()
        claim = dict(timeout=dict(pid=123, pgid=123))
        events = []
        with (patch.object(owned, 'snapshot', return_value=({123: claim['timeout']}, 'unit-ps')),
             patch.object(owned, 'authenticate', return_value=claim),
             patch.object(owned, 'identity', side_effect=lambda row: row),
             patch.object(owned, 'publish', side_effect=lambda *args: events.append(args[-1])),
             patch.object(owned.os, 'kill') as signal):
            self.assertEqual(owned.stop.__wrapped__(self.path), 0)
            signal.assert_called_once_with(123, owned.signal.SIGTERM)
        self.assertTrue(events[0]['signal_sent'])

    def test_F2_descendant_residual_is_pending_no_extra_kill(self):
        owned = G.owned_module()
        claim = dict(timeout=dict(pid=123, pgid=123))
        residual = dict(pid=124, pgid=123)
        events = []
        with (patch.object(owned, 'authenticate', return_value=claim),
             patch.object(owned, 'snapshot', return_value=({124: residual}, 'unit-ps')),
             patch.object(owned, 'publish', side_effect=lambda *args: events.append(args[-1])),
             patch.object(owned.os, 'kill') as signal):
            self.assertEqual(owned.postflight.__wrapped__(self.path), 1)
            signal.assert_not_called()
        self.assertEqual(events[0]['state'], 'pending')
        self.assertFalse(events[0]['additional_kill_performed'])
