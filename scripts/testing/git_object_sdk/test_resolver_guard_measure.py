"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import base64
import contextlib
import io
from pathlib import Path
import sys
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


class MeasureTests(ResolverCase):
    def test_two_roots_single_du_parser(self):
        roots = [M.TARGET, M.REGISTRY]
        raw = b''.join(str(n).encode() + b'\t' + str(p).encode() + b'\n' for n, p in zip((3, 7), roots))
        self.assertEqual(M.parse_resolver_du(raw, roots), [3, 7])
        for invalid in (raw + raw, raw.replace(b'3\t', b'-1\t'), raw.splitlines()[1] + b'\n'):
            with self.assertRaises(M.MeasurementError):
                M.parse_resolver_du(invalid, roots)

    def test_single_du_fixed_in_source(self):
        source = (POST / 'controller/measure.py').read_text()
        self.assertIn('("du", "-sk", *map(str, roots))', source)
        self.assertIn('require_within_deadlines(end, original)', source)
        self.assertEqual(M.SAMPLE_BUDGET_SECONDS, 1)
        self.assertEqual(M.MAX_DU_ATTEMPTS, 3)

    def sample(self, target=10, registry=20, free=12582912, sample_id='initial'):
        return dict(sample_id=sample_id, target_kib=target, registry_kib=registry,
                    free_kib=free, target_identity='1:2', registry_identity='1:3')

    def growth(self, initial, latest):
        fake = types.ModuleType('candidate_unit_package.acceptance')
        fake.ROOT = G.ROOT
        info = types.SimpleNamespace(st_dev=1, st_ino=2)
        registry_info = types.SimpleNamespace(st_dev=1, st_ino=3)
        def safe_data(path, directory=False):
            return types.SimpleNamespace(stat=lambda: registry_info if str(path).endswith('/registry') else info)
        with patch.dict(sys.modules, {'candidate_unit_package.acceptance': fake}), patch.object(F, 'safe', side_effect=safe_data), patch.object(Path, 'stat', return_value=info):
            return A.resolver_sample_values(initial, latest)

    def test_combined_growth(self):
        self.assertEqual(self.growth(self.sample(), self.sample(target=11, registry=22)), 3)

    def test_decrease_cannot_offset_other_root_growth(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(target=9000000), self.sample(target=0, registry=6291477))

    def test_registry_only_over_cap(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(), self.sample(registry=6291477))

    def test_target_only_over_cap(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(), self.sample(target=6291467))

    def test_floor_and_unknown_bool_rejected(self):
        for latest in (self.sample(free=12582911), self.sample(target=True)):
            with self.assertRaises(ValueError):
                self.growth(self.sample(), latest)

    def test_root_identity_swap_rejected(self):
        with self.assertRaises(ValueError):
            self.growth(self.sample(), dict(self.sample(), registry_identity='1:99'))

    def test_initial_absence_zero_only(self):
        with self.assertRaises(ValueError):
            self.growth(dict(self.sample(), registry_identity='absent'), self.sample())

    def test_resolver_native_record_raw_binding(self):
        value = self.sample()
        du = b'10\t' + str(M.TARGET).encode() + b'\n20\t' + str(M.REGISTRY).encode() + b'\n'
        df = b'Filesystem 1024-blocks Used Available Capacity Mounted on\ndev 99999999 0 12582912 1% /\n'
        def record(kind, raw):
            return dict(kind=kind, accepted=True, exit_code=0, stdout_b64=base64.b64encode(raw).decode(),
                        command=['df', '-k', '.'] if kind == 'df' else ['du', '-sk', str(M.TARGET), str(M.REGISTRY)],
                        started_monotonic=1, ended_monotonic=1.5)
        rows = [record('du', du), record('registry-du', du), record('df', df), record('resolver-du', du)]
        A.resolver_sample_records(rows, value)
        with self.assertRaises(ValueError):
            A.resolver_sample_records(rows, dict(value, registry_kib=21))
        with self.assertRaises(ValueError):
            A.resolver_sample_records(rows[:2], value)


class MeasurementBudgetTests(Files):
    def sample(self, du=0, df=0, audit=0, write_failure=False):
        now = [0.0]
        directory = self.path.joinpath(*self.fixture.baseline['measurement_relative'])
        directory.mkdir(parents=True)
        args = types.SimpleNamespace(deadline='600', output_dir=str(directory), sample_id='loop-1',
                                     initial=False, expected_identity='t', expected_registry_identity='r')
        self.ends = []
        def run(kind, argv, attempt, end, original, sample_id):
            self.ends.append((end, original))
            now[0] += du if kind == 'resolver-du' else df
            raw = ('10\t' + str(M.TARGET) + '\n20\t' + str(M.REGISTRY) + '\n').encode()
            return (100 if kind == 'df' else None), dict(exit_code=0, stdout_b64=base64.b64encode(raw).decode())
        def write(*args):
            now[0] += audit
            if write_failure:
                raise OSError('unit audit write failure')
        with (patch.object(M, 'ROOT', self.path),
              patch.object(M, 'time', types.SimpleNamespace(monotonic=lambda: now[0])),
              patch.object(M, 'resolver_root_state', return_value='owned'),
              patch.object(M, 'run_measurement', side_effect=run),
              patch.object(M, 'write_json_exclusive', side_effect=write),
              contextlib.redirect_stdout(io.StringIO())):
            return M.resolver_sample(args)

    def test_D1_du_df_same_original_single_ceiling(self):
        self.assertEqual(self.sample(du=.3, df=.3, audit=.05), 0)
        self.assertEqual(self.ends, [(1, 600), (1, 600)])

    def test_D1_measurement_audit_cannot_extend_after_du(self):
        self.assertNotEqual(self.sample(du=.9, audit=.11), 0)
        self.assertEqual(self.ends, [(1, 600)])

    def test_D1_measurement_after_df_audit_still_bounded(self):
        self.assertNotEqual(self.sample(du=.3, df=.3, audit=.11), 0)
        self.assertEqual(self.ends, [(1, 600), (1, 600)])

    def test_D1_measurement_failure_write_not_success(self):
        self.assertNotEqual(self.sample(write_failure=True), 0)
