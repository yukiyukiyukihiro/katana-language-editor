import json
from pathlib import Path
import tempfile
import release_kuc_adapter as A
from test_release_kuc_contract_v2 import three_consumers, raw, sha


class AdapterFixture:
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
