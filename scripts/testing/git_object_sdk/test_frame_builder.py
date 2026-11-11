"""In-memory HOST units. Never create, prepare, consume or launch a real attempt."""

import ast
import contextlib
import copy
import io
import importlib.util
import json
import os
from pathlib import Path
import unittest
from unittest.mock import patch

from .prefixedsupport.frame_builder_fixtures import builder, initial_inputs

BASE, B = builder(__file__)


class ReviewSchema(unittest.TestCase):
    def setUp(self):
        self.g = B.guard()
        g = self.g
        self.virtual = {}
        initial = initial_inputs(__file__, B)
        self.real_source = initial['guard']
        self.history = initial['history']
        self.old = initial['old']
        self.official = initial['official']
        self.old_manifests = initial['manifests']
        self.required = {str(g.OUT / 'controller' / n) for n in g.CONTROLLERS}
        self.required.add(str(g.ENGINE / 'msrv_capture_io.py'))
        self.git = {'/unit-cache/file': 'a' * 64}
        self.head = '0' * 40
        for name, value in dict(read=self.read, receipt=self.receipt, descriptor=self.desc,
                                load=lambda p: g.decode(self.read(p)),
                                mandatory_files=lambda copied=False: {Path(p) for p in self.required},
                                git_inventory=self.git_inventory, require_cached_git=lambda raw: None,
                                git_raw=self.git_raw, registry_base=lambda: None,
                                verify_runtime_tools=lambda tools: None).items():
            ctx = patch.object(g, name, value)
            ctx.start()
            self.addCleanup(ctx.stop)
        self.virtual[str(B.HISTORY)] = json.dumps(self.history).encode()
        self.old_desc = self.put('/unit/old.lock', self.old)
        history_manifests = {n: digest for n, digest in self.history['files'].items() if n.endswith('Cargo.toml')}
        inv = self.put_json('/unit/old-inventory.json', B.old_inventory(g, self.old, history_manifests))
        status = self.put('/unit/status.nul', b' M Cargo.toml\0')
        observation = B.parent_observation(g, self.head, 'release/v0.1.0', inv, status)
        self.obs = self.put_json('/unit/observation.json', observation)
        manifests = {n: self.put('/unit/old/' + n, self.old_manifests[n]) for n in g.MANIFESTS}
        implementation = {p: g.sha(b'unit implementation') for p in self.required}
        for p in implementation:
            self.virtual[p] = b'unit implementation'
        binaries = {n: self.put('/unit/bin/' + n, b'unit binary') for n in ('cargo', 'rustc', 'python')}
        runtime = {n: self.put('/unit/runtime/' + n, b'unit runtime') for n in g.RUNTIME_TOOLS}
        official = {n: self.put('/unit/official/' + n, raw) for n, raw in self.official.items()}
        git = self.put_json('/unit/git.json', self.git)
        self.review = B.review_value(g, self.obs, self.old_desc, manifests, implementation,
                                     binaries, official, runtime, git)

    def git_inventory(self, old_lock):
        self.assertEqual(old_lock, self.old)
        return self.git

    def read(self, path, *args):
        return self.virtual[str(path)]

    def desc(self, path):
        return dict(path=str(path), sha256=self.g.sha(self.read(path)))

    def receipt(self, value):
        self.g.keys(value, ('path', 'sha256'))
        raw = self.read(value['path'])
        self.g.require(self.g.sha(raw) == value['sha256'], 'unit descriptor changed')
        return raw

    def put(self, path, raw):
        self.virtual[path] = raw
        return self.desc(path)

    def put_json(self, path, value):
        return self.put(path, json.dumps(value).encode())

    def git_raw(self, *args):
        if args == ('rev-parse', 'HEAD'):
            return (self.head + '\n').encode()
        if args == ('symbolic-ref', '--short', 'HEAD'):
            return b'release/v0.1.0\n'
        raise AssertionError(args)

    def test_real_validate_review_accepts_complete_schema(self):
        self.g.validate_review(self.review)
        self.assertEqual(set(self.review), set(B.schema_keys(self.real_source, 'validate_review', 'review')))
        observation = self.g.decode(self.receipt(self.obs))
        self.assertEqual(set(observation), set(B.schema_keys(self.real_source, 'validate_review', 'observation')))
        self.assertEqual(set(self.review['replacements'][0]),
                         set(B.schema_keys(self.real_source, 'validate_review', 'row')))
        self.assertEqual(len(self.g.package_map(self.old)), 724)

    def test_every_top_level_required_key_and_unknown_key(self):
        for key in B.schema_keys(self.real_source, 'validate_review', 'review'):
            with self.subTest(missing=key):
                bad = copy.deepcopy(self.review)
                del bad[key]
                with self.assertRaises(ValueError):
                    self.g.validate_review(bad)
        bad = dict(self.review, approval=True)
        with self.assertRaises(ValueError):
            self.g.validate_review(bad)

    def test_every_parent_observation_required_key_and_unknown_key(self):
        original = self.g.decode(self.receipt(self.obs))
        for key in (*B.schema_keys(self.real_source, 'validate_review', 'observation'), 'unknown'):
            with self.subTest(field=key):
                bad = dict(original)
                if key == 'unknown':
                    bad[key] = True
                else:
                    del bad[key]
                review = dict(self.review, parent_observation=self.put_json('/unit/bad-obs', bad))
                with self.assertRaises(ValueError):
                    self.g.validate_review(review)

    def test_every_replacement_required_key(self):
        for key in (*B.schema_keys(self.real_source, 'validate_review', 'row'), 'unknown'):
            with self.subTest(missing=key):
                bad = copy.deepcopy(self.review)
                if key == 'unknown':
                    bad['replacements'][0][key] = True
                else:
                    del bad['replacements'][0][key]
                with self.assertRaises(ValueError):
                    self.g.validate_review(bad)

    def test_semantic_mutations_rejected(self):
        cases = [dict(schema='other'), dict(repo='/other'), dict(release='0.2.0'),
                 dict(fixed_target='other'), dict(manifest_after={}), dict(old_manifests={}),
                 dict(implementation_files={}), dict(official_records={}), dict(replacements=[]),
                 dict(runtime_tools={}), dict(git_source_inventory=self.put_json('/unit/badgit', {})),
                 dict(old_before=self.put('/unit/wrong.lock', b'version = 4\n'))]
        for case in cases:
            with self.subTest(change=list(case)):
                with self.assertRaises(ValueError):
                    self.g.validate_review(dict(self.review, **case))

    def test_observation_semantic_mutations(self):
        original = self.g.decode(self.receipt(self.obs))
        cases = dict(schema='other', observation_kind='invented_approval', recorded=False,
                     observed_at='yesterday', repo='/other', head='1' * 40, branch='master',
                     old_lock_sha256='a' * 64, old_lock_package_count=723,
                     historical_before_observation=self.put('/unit/history-other', b'{}'))
        for field, value in cases.items():
            with self.subTest(field=field):
                bad = dict(original, **{field: value})
                review = dict(self.review, parent_observation=self.put_json('/unit/modified-obs', bad))
                with self.assertRaises(ValueError):
                    self.g.validate_review(review)

    def test_implementation_changed_and_controller_missing(self):
        path = next(iter(self.required))
        bad = copy.deepcopy(self.review)
        del bad['implementation_files'][path]
        with self.assertRaises(ValueError):
            self.g.validate_review(bad)
        self.virtual[path] = b'changed'
        with self.assertRaises(ValueError):
            self.g.validate_review(self.review)

    def test_official_old_new_and_checksum_revalidated(self):
        for name in self.review['official_records']:
            with self.subTest(package=name):
                bad = copy.deepcopy(self.review)
                bad['official_records'][name] = self.put('/unit/bad-record', b'{}\n')
                with self.assertRaises(ValueError):
                    self.g.validate_review(bad)

    def test_duplicate_replacement_rejected(self):
        bad = copy.deepcopy(self.review)
        bad['replacements'][1] = copy.deepcopy(bad['replacements'][0])
        with self.assertRaises(ValueError):
            self.g.validate_review(bad)

    def test_parent_builder_through_real_prepare_and_verify_in_memory_only(self):
        g = self.g
        for path in self.required:
            del self.virtual[path]
        retained = {'Cargo.lock': self.old_desc}
        for name in self.history['files']:
            if name.endswith('Cargo.toml'):
                raw = (BASE / 'retained/old' / name).read_bytes()
                retained[name] = self.put('/unit/retained/' + name, raw)
                self.virtual[str(g.ROOT / name)] = raw
        for name in g.MANIFESTS:
            self.virtual[str(g.ROOT / name)] = (BASE / 'retained/manifest-candidates' / name).read_bytes()
        self.virtual[str(g.ROOT / 'Cargo.lock')] = self.old
        for name in g.CONTROLLERS:
            self.virtual[str(B.CONTROLLER / name)] = b'unit controller ' + name.encode()
            self.virtual[str(BASE / 'retained/controller15' / name)] = b'unit controller ' + name.encode()
        self.virtual[str(B.CURRENT_SOURCE)] = b'{}'
        self.virtual[str(B.CORRECTION)] = b'unit correction'
        self.virtual[str(Path(B.__file__))] = b'unit builder'
        self.put_json(str(BASE / 'PIN-MANIFEST.json'), dict(candidate_artifacts={
            str(Path(B.__file__).relative_to(B.ROOT)): g.sha(b'unit builder')}))
        observed = dict(retained_old=retained, official_records=self.review['official_records'])
        binaries = {name: self.put(str(path), b'unit binary') for name, path in
                    dict(cargo=g.TOOLCHAIN / 'cargo', rustc=g.TOOLCHAIN / 'rustc', python=g.PYTHON).items()}
        state = dict(head=(self.head + '\n').encode().hex(),
                     branch=b'refs/heads/release/v0.1.0\n'.hex(), stashes='', index='', refs='')
        def write(path, raw):
            self.assertTrue(str(path) not in self.virtual, 'exclusive virtual write: ' + str(path))
            return self.put(str(path), raw)
        def mandatory(copied=True):
            paths = {g.OUT / 'controller' / name for name in g.CONTROLLERS}
            if copied:
                paths.update(g.FRAME / 'controller' / name for name in g.CONTROLLERS)
            return paths
        def git_raw(*args):
            if args == ('status', '--porcelain=v1', '-z'):
                return b' M Cargo.toml\0'
            return self.git_raw(*args)
        def universe():
            return {str(g.ROOT / n): dict(kind='file', sha256=g.sha(self.read(g.ROOT / n)))
                    for n in g.MANIFESTS}
        original_lexists = B.os.path.lexists
        def virtual_lexists(path):
            candidate = str(path)
            return candidate in self.virtual or any(
                Path(candidate) in Path(name).parents for name in self.virtual)
        with contextlib.ExitStack() as stack:
            for target, name, value in ((g, 'write', write), (g, 'safe', lambda *a: None),
                    (g, 'mandatory_files', mandatory), (g, 'git_raw', git_raw),
                    (g, 'source_universe', universe), (g, 'git_state', lambda: state),
                    (g, 'absent_configs', lambda: []),
                    (B, 'verify_pins', lambda guard: observed),
                    (B, 'capacity', lambda guard: None),
                    (B, 'tools', lambda guard: (binaries, self.review['runtime_tools'])),
                    (B, 'foreign_gate', lambda guard: {'unit_only': True}),
                    (B.os, 'getpriority', lambda *a: 19),
                    (B.os.path, 'lexists', virtual_lexists)):
                stack.enter_context(patch.object(target, name, value))
            self.assertFalse(B.os.path.lexists(g.OUT))
            self.assertFalse(B.os.path.lexists(g.OUT / 'child'))
            self.virtual[str(g.OUT)] = b'virtual directory marker'
            self.assertTrue(B.os.path.lexists(g.OUT))
            with self.assertRaisesRegex(ValueError, 'fixed attempt already exists'):
                B.no_attempt(g)
            del self.virtual[str(g.OUT)]
            self.virtual[str(g.OUT / 'child')] = b'virtual child file'
            self.assertTrue(B.os.path.lexists(g.OUT))
            self.assertTrue(B.os.path.lexists(g.OUT / 'child'))
            with self.assertRaisesRegex(ValueError, 'fixed attempt already exists'):
                B.no_attempt(g)
            del self.virtual[str(g.OUT / 'child')]
            stack.enter_context(patch.object(Path, 'mkdir'))
            stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            B.prepare_parent(g, True)
        self.assertIs(B.os.path.lexists, original_lexists)
        self.assertEqual(self.read(g.OUT / 'prepare.complete'), b'prepared-unexecuted\n')
        self.assertNotIn(str(g.FRAME / 'resolver-consumed.json'), self.virtual)
        review = g.decode(self.read(g.FRAME / 'resolver-review.json'))
        self.assertEqual(len(review['implementation_files']) >= 15, True)
        freeze = g.decode(self.read(g.FRAME / 'resolver-freeze.json'))
        self.assertEqual(len(freeze['source17']), 17)
        self.assertEqual(len(freeze['controller_files']), 15)
        self.assertEqual(freeze['frame_id'], 'dependency-owned-resolver-attempt-01')


class Safety(unittest.TestCase):
    def test_real_tool_descriptors_and_runtime_hash_revalidation(self):
        g = B.guard()
        binary, runtime = B.tools(g)
        self.assertEqual(set(binary), {'cargo', 'rustc', 'python'})
        self.assertEqual(set(runtime), g.RUNTIME_TOOLS)
        bad = copy.deepcopy(runtime)
        bad['bash']['sha256'] = '0' * 64
        with self.assertRaises(ValueError):
            g.verify_runtime_tools(bad)

    def test_fixed_absent_is_allowed_existing_and_dangling_symlink_rejected(self):
        g = B.guard()
        with patch.object(g, 'safe'), patch.object(B.os.path, 'lexists', return_value=False):
            B.no_attempt(g)
        for case in ('directory', 'dangling symlink', 'consumed root'):
            with self.subTest(case=case), patch.object(B.os.path, 'lexists', return_value=True):
                with self.assertRaises(ValueError):
                    B.no_attempt(g)

    def test_parent_preconditions_fail_before_any_mkdir(self):
        g = B.guard()
        with patch.object(Path, 'mkdir', side_effect=AssertionError('actual write forbidden')):
            with self.assertRaises(ValueError):
                B.prepare_parent(g, False)
            with patch.object(B.os, 'getpriority', return_value=0):
                with self.assertRaises(ValueError):
                    B.prepare_parent(g, True)

    def test_builder_only_uses_prepare_and_verify_not_consumption_or_cargo(self):
        syntax = ast.parse((Path(B.__file__)).read_text())
        calls = [n for n in ast.walk(syntax) if isinstance(n, ast.Call)]
        methods = {n.func.attr for n in calls if isinstance(n.func, ast.Attribute)}
        self.assertFalse({'consume', 'collect', 'unlink', 'rmdir', 'kill', 'killpg'} & methods)
        self.assertTrue({'validate_review', 'prepare', 'verify_prepared'} <= methods)
        for n in calls:
            if isinstance(n.func, ast.Name) and n.func.id == 'bounded_command':
                self.assertIn(ast.literal_eval(n.args[0].elts[0]), ('/bin/ps',)) if isinstance(n.args[0].elts[0], ast.Constant) else None

    def test_limits_are_unchanged(self):
        g = B.guard()
        self.assertEqual(g.LIMITS, dict(free_floor_kib=12582912, growth_cap_kib=6291456,
            timeout_seconds=600, kill_grace_seconds=10, sample_seconds=1, foreign_seconds=0.5,
            nice_min=19, jobs=1, rust_test_threads=1, rayon_threads=1))
        self.assertEqual(len(g.CONTROLLERS), 15)
        self.assertEqual(g.OUT.name, 'dependency-owned-resolver-attempt-01')

    def test_foreign_positive_and_unknown_yield_own(self):
        g = B.guard()
        for rows in (b'12 cargo cargo katana-render-runtime\n', b'bad\n'):
            with self.subTest(rows=rows), patch.object(B, 'bounded_command', return_value=rows):
                with self.assertRaises(ValueError):
                    B.foreign_gate(g)
        with patch.object(B, 'bounded_command', side_effect=[b'12 rustc rustc\n', b'p12\n']):
            with self.assertRaises(ValueError):
                B.foreign_gate(g)
        with patch.object(B, 'bounded_command', side_effect=[b'12 rustc rustc\n', b'p12\nn/other\n']):
            self.assertTrue(B.foreign_gate(g)['no_foreign_signal'])

    def test_resource_failure_precedes_write(self):
        g = B.guard()
        with patch.object(B.os, 'statvfs') as stats:
            stats.return_value.f_bavail = 1
            stats.return_value.f_frsize = 4096
            with self.assertRaises(ValueError):
                B.capacity(g)


if __name__ == '__main__':
    unittest.main(verbosity=2)
