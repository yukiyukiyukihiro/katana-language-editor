"""Finite I/O/schema units. Every process receipt is SYNTHETIC, never release proof."""
from contextlib import redirect_stdout, redirect_stderr
from copy import deepcopy
import hashlib
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch


from git_object_sdk import msrv_files as F
import release_kuc_adapter as A
from test_release_kuc_contract_v2 import three_consumers, raw, sha


class AdapterTests(unittest.TestCase):
    def setUp(self):
        self.scratch = tempfile.TemporaryDirectory(prefix='synthetic-kuc-adapter-')
        self.addCleanup(self.scratch.cleanup)
        root = Path(self.scratch.name).resolve()
        self.repo, self.frame = root / 'repo', root / 'owned-frame'
        self.repo.mkdir()
        self.frame.mkdir()
        self.c, manifests, lock, metadata, _ = three_consumers()
        self.plan = dict(schema='kle-release-kuc-plan-v1',
            cargo=self.write(self.repo / 'toolchain/cargo', b'SYNTHETIC NOT EXECUTABLE'),
            rustc=self.write(self.repo / 'toolchain/rustc', b'SYNTHETIC NOT EXECUTABLE'),
            env={}, platform='all-targets', profile='dev', features=[],
            all_features=False, no_default_features=False)
        self.plan['env'] = {'RUSTC': self.plan['rustc']['path']}
        self.context = dict(cargo_version='cargo 99.0.0 (synthetic-unit-only)',
            host='synthetic-unit-host', platform='all-targets', profile='dev',
            features=[], all_features=False, no_default_features=False,
            locked=True, no_deps=False, format_version=1)
        self.c['metadata_context'] = self.context
        metadata['workspace_root'] = str(self.repo)
        for package in metadata['packages'][1:]:
            package['manifest_path'] = package['manifest_path'].replace('/unit-only', str(self.repo))
            for dep in package['dependencies']:
                if 'path' in dep:
                    dep['path'] = dep['path'].replace('/unit-only', str(self.repo))
        self.metadata = metadata
        sources, inputs = {}, {}
        for relative, data in {**manifests, 'Cargo.lock': lock}.items():
            desc = self.write(self.repo / relative, data)
            sources[desc['path']] = desc['sha256']
            inputs[relative] = desc
        for relative, data in {A.CONTRACT: raw(self.c), A.PLAN: raw(self.plan),
                               **{p: b'SYNTHETIC SOURCE PIN ONLY' for p in A.HELPERS}}.items():
            desc = self.write(self.repo / relative, data)
            sources[desc['path']] = desc['sha256']
        for name in ('cargo', 'rustc'):
            desc = self.plan[name]
            sources[desc['path']] = desc['sha256']
        self.binding_data = dict(schema=A.SCHEMA, repo=str(self.repo), frame=str(self.frame),
            run_id='SYNTHETIC-UNIT-NOT-OWNED', owned_pgid=12345, release='1.2.3',
            sources=sources, receipt={'path': str(self.frame / 'receipt.json'), 'sha256': '0' * 64})
        owned = A.binding(self.binding_data)
        outputs = {'cargo-version': (self.context['cargo_version'] + '\nhost: synthetic-unit-host\n').encode(),
            'rustc-version': b'rustc 99.0.0 (synthetic-unit-only)\nhost: synthetic-unit-host\n',
            'metadata': raw(self.metadata), 'compiler': b'SYNTHETIC UNIT ONLY; NO COMPILER RAN'}
        self.records = {}
        processes = {}
        for index, role in enumerate(('cargo-version', 'rustc-version', 'metadata', 'compiler')):
            directory = self.frame / role
            stdout = self.write(directory / 'stdout.raw', outputs[role])
            stderr = self.write(directory / 'stderr.raw', b'')
            record = dict(argv=A.commands(owned, self.plan)[role], env=dict(self.plan['env']),
                cwd=str(self.repo), pid=100 + index, pgid=12345, exit_code=0, completed=True,
                started_ns=100 + index * 10, finished_ns=105 + index * 10,
                stdout=stdout, stderr=stderr)
            self.records[role] = record
            processes[role] = self.write(directory / 'process.json', raw(record))
        self.envelope = dict(schema=A.SCHEMA, run_id=owned.run_id, inputs=inputs,
            processes=processes, metadata_context=self.context)
        self.refresh()

    def write(self, path, data):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return {'path': str(path), 'sha256': sha(data)}

    def refresh(self):
        self.binding_data['receipt'] = self.write(self.frame / 'receipt.json', raw(self.envelope))
        self.owned = A.binding(self.binding_data)

    def change_process(self, role, field, value):
        self.records[role][field] = value
        self.envelope['processes'][role] = self.write(self.frame / role / 'process.json', raw(self.records[role]))
        self.refresh()

    def invoke(self):
        return A.validate_owned(self.owned)

    def test_fixture_only_accepts_exact_raw_and_never_approves_release(self):
        result = self.invoke()
        self.assertTrue(result['contract_satisfied'])
        self.assertFalse(result['release_approved'])
        self.assertEqual(result['metadata_sha256'], sha(raw(self.metadata)))
        self.assertEqual(result['metadata_context'], self.context)

    def test_one_authenticated_read_then_path_replacement_uses_same_bytes(self):
        original, calls = F.receipt, []
        target = self.records['metadata']['stdout']['path']
        def race(desc):
            calls.append(desc['path'])
            data = original(desc)
            if desc['path'] == target:
                Path(target).write_bytes(b'{"substituted":true}')
            return data
        with patch.object(F, 'receipt', side_effect=race):
            result = self.invoke()
        self.assertEqual(result['metadata_sha256'], sha(raw(self.metadata)))
        self.assertEqual(len(calls), len(set(calls)))

    def test_raw_changed_before_read_rejects(self):
        Path(self.records['metadata']['stdout']['path']).write_bytes(b'{}')
        with self.assertRaisesRegex(ValueError, 'raw descriptor changed'):
            self.invoke()

    def test_fixed_contract_cannot_be_replaced_by_receipt_or_environment(self):
        self.envelope['contract'] = {'latest': '99.99.99'}
        self.refresh()
        with patch.dict('os.environ', {'KUC_VERSION': '99.99.99', 'KUC_CONTRACT': '/tmp/other'}):
            with self.assertRaisesRegex(ValueError, 'owned receipt schema'):
                self.invoke()
        self.envelope.pop('contract')
        self.refresh()
        self.binding_data['sources'].pop(str(self.repo / A.CONTRACT))
        self.owned = A.binding(self.binding_data)
        with self.assertRaisesRegex(ValueError, 'source missing from trusted freeze'):
            self.invoke()

    def test_metadata_duplicate_json_is_rejected_on_same_authenticated_raw(self):
        desc = self.write(self.frame / 'metadata/stdout.raw', b'{"version":1,"version":1}')
        self.change_process('metadata', 'stdout', desc)
        with self.assertRaisesRegex(ValueError, 'duplicate JSON key'):
            self.invoke()

    def test_binding_schema_and_boolean_integer_are_strict(self):
        for key, value in (('owned_pgid', True), ('unknown', 1), ('schema', 'v0')):
            with self.subTest(key=key), self.assertRaises(ValueError):
                A.binding({**self.binding_data, key: value})

    def test_process_unknown_field_and_missing_role_reject(self):
        self.change_process('metadata', 'timeout', False)
        with self.assertRaisesRegex(ValueError, 'process schema'):
            self.invoke()
        self.envelope['processes'].pop('compiler')
        self.refresh()
        with self.assertRaisesRegex(ValueError, 'process roles schema'):
            self.invoke()

    def test_stale_or_reordered_compiler_receipt_rejects(self):
        self.change_process('compiler', 'started_ns', 1)
        with self.assertRaisesRegex(ValueError, 'observation order'):
            self.invoke()

    def test_conflicting_descriptor_rejects(self):
        reads = A.AuthenticatedReads()
        desc = self.envelope['processes']['metadata']
        reads.raw(desc)
        with self.assertRaisesRegex(ValueError, 'conflicting descriptor'):
            reads.raw({**desc, 'sha256': 'f' * 64})

    def test_process_command_context_environment_exit_ownership_are_not_assertions(self):
        cases = [(0, 'argv', [self.plan['cargo']['path'], 'metadata', '--no-deps']),
                 (1, 'env', {'RUSTC': '/different'}), (2, 'cwd', '/elsewhere'),
                 (3, 'exit_code', 7), (4, 'exit_code', False), (5, 'completed', False),
                 (6, 'pid', True), (7, 'pgid', 777), (8, 'finished_ns', 1)]
        for case, field, value in cases:
            with self.subTest(case=case, field=field):
                prior = deepcopy(self.records['metadata'])
                self.change_process('metadata', field, value)
                with self.assertRaises(ValueError):
                    self.invoke()
                self.records['metadata'] = prior
                self.change_process('metadata', field, prior[field])

    def test_missing_or_extra_receipt_field_rejects(self):
        for key in ('metadata_context', 'unknown'):
            prior = deepcopy(self.envelope)
            if key == 'unknown':
                self.envelope[key] = True
            else:
                self.envelope.pop(key)
            self.refresh()
            with self.assertRaisesRegex(ValueError, 'owned receipt schema'):
                self.invoke()
            self.envelope = prior

    def test_duplicate_nested_key_nonfinite_and_overflow_reject(self):
        for data in (b'{"x":{"a":1,"a":2}}', b'{"a":NaN}', b'{"a":1e999}', b'\xff'):
            self.binding_data['receipt'] = self.write(self.frame / 'receipt.json', data)
            self.owned = A.binding(self.binding_data)
            with self.assertRaises((ValueError, UnicodeError)):
                self.invoke()

    def test_context_strict_types_and_derived_values(self):
        for field, value in (('locked', 1), ('format_version', True),
                             ('cargo_version', 'invented'), ('profile', 'release')):
            prior = deepcopy(self.context)
            self.envelope['metadata_context'] = {**prior, field: value}
            self.refresh()
            with self.assertRaises((ValueError, A.PolicyError)):
                self.invoke()

    def test_profile_requires_actual_matching_compiler_process(self):
        self.change_process('compiler', 'argv', self.records['compiler']['argv'] + ['--release'])
        with self.assertRaisesRegex(ValueError, 'actual command differs'):
            self.invoke()

    def test_manifest_lock_inventory_and_exact_source_bytes(self):
        for relative in ('Cargo.toml', 'Cargo.lock'):
            path = self.repo / relative
            prior = path.read_bytes()
            path.write_bytes(prior + b'\n')
            with self.assertRaisesRegex(ValueError, 'raw descriptor changed'):
                self.invoke()
            path.write_bytes(prior)
        self.envelope['inputs'].pop('Cargo.lock')
        self.refresh()
        with self.assertRaisesRegex(ValueError, 'input inventory schema'):
            self.invoke()

    def test_metadata_root_must_be_actual_owned_cwd(self):
        data = raw({**self.metadata, 'workspace_root': '/elsewhere'})
        desc = self.write(self.frame / 'metadata/stdout.raw', data)
        self.change_process('metadata', 'stdout', desc)
        with self.assertRaisesRegex(ValueError, 'metadata cwd/root mismatch'):
            self.invoke()

    def test_frame_escape_and_symlink_reject(self):
        outside = self.write(self.repo / 'outside.raw', raw(self.metadata))
        self.change_process('metadata', 'stdout', outside)
        with self.assertRaisesRegex(ValueError, 'outside owned frame'):
            self.invoke()
        link = self.frame / 'symlink.raw'
        link.symlink_to(outside['path'])
        self.change_process('metadata', 'stdout', {**outside, 'path': str(link)})
        with self.assertRaisesRegex(ValueError, 'symlink'):
            self.invoke()

    def test_finite_command_plan_features_platform_and_no_profile_on_metadata(self):
        plan = deepcopy(self.plan)
        plan.update(features=['kle-storybook/native-acceptance'], all_features=True,
                    no_default_features=True, platform='synthetic-target', profile='release')
        commands = A.commands(self.owned, A.plan_document(raw(plan)))
        self.assertNotIn('--profile', commands['metadata'])
        self.assertIn('--filter-platform', commands['metadata'])
        self.assertIn('--target', commands['compiler'])
        self.assertIn('--profile', commands['compiler'])
        self.assertNotIn('--no-deps', commands['metadata'])
        self.assertIn('--locked', commands['metadata'])

    def test_plan_no_unknown_fields_or_environment_compiler_redirect(self):
        for field, value in (('latest', True), ('profile', 'custom'), ('all_features', 1),
                             ('features', ['a', 'a']), ('env', {'RUSTC': '/wrong'})):
            with self.subTest(field=field), self.assertRaises(ValueError):
                A.plan_document(raw({**self.plan, field: value}))

    def test_cli_shared_json_and_tsv_and_error_exit(self):
        desc = self.write(self.frame / 'binding.json', raw(self.binding_data))
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            self.assertEqual(A.main([desc['path'], desc['sha256']]), 0)
        self.assertTrue(json.loads(out.getvalue())['contract_satisfied'])
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(A.main([desc['path'], desc['sha256'], '--format', 'tsv']), 0)
        self.assertEqual(out.getvalue(), 'katana-ui-core\t9.8.7\n')
        with redirect_stderr(err):
            self.assertEqual(A.main([desc['path'], '0' * 64]), 1)
        self.assertIn('governance:', err.getvalue())


if __name__ == '__main__':
    unittest.main()
