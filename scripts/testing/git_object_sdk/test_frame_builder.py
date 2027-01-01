"""In-memory HOST units. Never create, prepare, consume or launch a real attempt."""

import ast
import copy
from pathlib import Path
import unittest
from unittest.mock import patch

from .prefixedsupport.frame_builder_fixtures import builder, initial_inputs
from .prefixedsupport.builder_cases_parent import check_preparation
from .prefixedsupport.builder_cases_review import configure_review, review_put, review_put_json, review_receipt

BASE, B = builder(__file__)


class ReviewSchema(unittest.TestCase):

    def setUp(self):
        configure_review(self, __file__, B, initial_inputs, patch)

    def test_real_validate_review_accepts_complete_schema(self):
        self.g.validate_review(self.review)
        self.assertEqual(set(self.review), set(B.schema_keys(self.real_source, 'validate_review', 'review')))
        observation = self.g.decode(review_receipt(self, self.obs))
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
        original = self.g.decode(review_receipt(self, self.obs))
        for key in (*B.schema_keys(self.real_source, 'validate_review', 'observation'), 'unknown'):
            with self.subTest(field=key):
                bad = dict(original)
                if key == 'unknown':
                    bad[key] = True
                else:
                    del bad[key]
                review = dict(self.review, parent_observation=review_put_json(self, '/unit/bad-obs', bad))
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
                 dict(runtime_tools={}), dict(git_source_inventory=review_put_json(self, '/unit/badgit', {})),
                 dict(old_before=review_put(self, '/unit/wrong.lock', b'version = 4\n'))]
        for case in cases:
            with self.subTest(change=list(case)):
                with self.assertRaises(ValueError):
                    self.g.validate_review(dict(self.review, **case))

    def test_observation_semantic_mutations(self):
        original = self.g.decode(review_receipt(self, self.obs))
        cases = dict(schema='other', observation_kind='invented_approval', recorded=False,
                     observed_at='yesterday', repo='/other', head='1' * 40, branch='master',
                     old_lock_sha256='a' * 64, old_lock_package_count=723,
                     historical_before_observation=review_put(self, '/unit/history-other', b'{}'))
        for field, value in cases.items():
            with self.subTest(field=field):
                bad = dict(original, **{field: value})
                review = dict(self.review, parent_observation=review_put_json(self, '/unit/modified-obs', bad))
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
                bad['official_records'][name] = review_put(self, '/unit/bad-record', b'{}\n')
                with self.assertRaises(ValueError):
                    self.g.validate_review(bad)

    def test_duplicate_replacement_rejected(self):
        bad = copy.deepcopy(self.review)
        bad['replacements'][1] = copy.deepcopy(bad['replacements'][0])
        with self.assertRaises(ValueError):
            self.g.validate_review(bad)

    def test_parent_builder_through_real_prepare_and_verify_in_memory_only(self):
        check_preparation(self, BASE, B)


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
