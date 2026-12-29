"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import ast
import hashlib
import json
import os
import types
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


class AdditionalBoundaryTests(Files):
    def test_unknown_operation_and_options_rejected_before_process(self):
        for case, argv in ((0, ['run-anything']), (1, ['verify', '--mode', 'online']),
                           (2, ['verify', '--timeout-pid', '123']), (3, ['verify', '--repo', '/tmp']),
                           (4, ['collect', '--output', '/tmp'])):
            with self.subTest(case=case), self.assertRaises((SystemExit, ValueError)):
                G.main(argv)

    def test_old_removed_record_may_be_yanked_but_not_adopted(self):
        raw = json.dumps(dict(name='removed', vers='1.0.0', cksum='a' * 64, yanked=True)).encode()
        value = G.official_record(raw, 'removed', '1.0.0', 'a' * 64, require_available=False)
        self.assertTrue(value['yanked'])
        with self.assertRaises(ValueError):
            G.official_record(raw, 'removed', '1.0.0', 'a' * 64)

    def test_freeze_extra_approval_rejected(self):
        with self.assertRaises(ValueError):
            G.validate_freeze(dict(approved=True))

    def test_review_extra_command_rejected(self):
        with self.assertRaises(ValueError):
            G.validate_review(dict(command=['anything']))

    def test_postimages_compile_without_bytecode_or_execution(self):
        for path in POST.rglob('*.py'):
            compile(path.read_bytes(), str(path), 'exec', dont_inherit=True)

    def test_byte_identical_capture(self):
        original = self.fixture.data / 'host-capture.data'
        self.assertEqual((BASE / 'raw/capture.py').read_bytes(), original.read_bytes())
        self.assertEqual(hashlib.sha256(original.read_bytes()).hexdigest(),
                         '6a0e0dd511bab48dfd8c849158b9f8499710ee70898679a2be4fd6916a37f53b')

    def test_host_limits_are_real_not_self_reported(self):
        import resource
        self.assertGreaterEqual(os.getpriority(os.PRIO_PROCESS, 0), 19)
        self.assertEqual(resource.getrlimit(resource.RLIMIT_CPU), (180, 180))
        self.assertEqual(resource.getrlimit(resource.RLIMIT_NOFILE), (256, 256))
        self.assertEqual(resource.getrlimit(resource.RLIMIT_FSIZE), (128 * 1024 ** 2, 128 * 1024 ** 2))


class ProcessUnitDataTests(Files):
    def value(self, role='update'):
        stdout = self.file('stdout.raw', b'unit-data')
        stderr = self.file('stderr.raw', b'')
        value = dict(argv=G.fixed_commands()[role], env=G.fixed_env(role in ('update', 'fetch')),
                     cwd=str(G.ROOT), pid=123, pgid=os.getpgrp(), exit_code=0, completed=True,
                     started_ns=1, finished_ns=2, stdout=G.descriptor(stdout), stderr=G.descriptor(stderr))
        scope = types.SimpleNamespace(binding={'run_id': 'unit-data'})
        return value, scope

    def test_process_fixture_authentication_not_provenance(self):
        value, scope = self.value()
        with patch.object(G, 'load', return_value={'run_id': 'unit-data'}):
            G.authenticate_process('update', value, scope, self.path)

    def test_nonzero_incomplete_wrong_command_env_cwd_group(self):
        mutations = dict(exit_code=1, completed=False, argv=['arbitrary'], env={}, cwd='/tmp',
                         pgid=os.getpgrp() + 1, pid=True, finished_ns=0)
        for key in ('exit_code', 'completed', 'argv', 'env', 'cwd', 'pgid', 'pid', 'finished_ns'):
            changed = mutations[key]
            value, scope = self.value() if not (self.path / 'stdout.raw').exists() else self.cached
            self.cached = (value, scope)
            with self.subTest(key=key), self.assertRaises(ValueError):
                G.authenticate_process('update', dict(value, **{key: changed}), scope, self.path)

    def test_real_capture_is_callable_fixed_path_not_fixture_executable(self):
        tree = ast.parse((POST / 'controller/resolver_guard.py').read_text())
        collect = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'collect')
        calls = [n for n in ast.walk(collect) if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute)
                 and n.func.attr == '_capture_process']
        self.assertEqual(len(calls), 1)
        self.assertIsInstance(calls[0].args[0], ast.Subscript)
