"""Module-owned real filesystem fixtures for ordinary unittest discovery."""

import hashlib
import json
from pathlib import Path
import shutil
import tempfile
import types
import unittest

from .msrv_fixtures import RESOURCES, runtime_directory
from .. import contract as C

PIN_SHA256 = 'a23789130c230be447b0f8eb902de8e2c8185dde56a7430738fb9881978cc52d'
DATA = RESOURCES / 'normal-entry-v4'
PINS = RESOURCES / 'normal-entry-v6' / 'pins.json'
SDK = Path('scripts/testing/git_object_sdk')


def checksum(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError('fixture requires an immutable regular input: ' + str(path))
    return hashlib.sha256(path.read_bytes()).hexdigest()


def authenticated_bytes(path, expected):
    if path.is_symlink() or not path.is_file():
        raise ValueError('fixture requires an immutable regular input: ' + str(path))
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError('fixture controller changed: ' + path.name)
    return raw


def authenticated_manifest17():
    contract = C.load_contract()
    retained = RESOURCES / 'relevant-git-v1/builder-inputs/retained/old'
    # 現checkoutを混ぜず、固定契約の全原本を認証してから呼出側へ渡す。
    return {relative: authenticated_bytes(retained / relative, expected)
            for relative, expected in contract['manifest17_after'].items()}


def authenticated_guard(path, expected, *, name='normal_entry_frame_guard', package='', module=None):
    raw = authenticated_bytes(path, expected)
    guard = types.ModuleType(name) if module is None else module
    guard.__file__ = str(path)
    guard.__package__ = package
    # 認証した同一bufferだけを実行し、path再読込みとpyc選択を避ける。
    exec(compile(raw, str(path), 'exec', dont_inherit=True), guard.__dict__)
    return guard


def require_controller_inventory(controller, pins):
    sdk = pins['controllers']
    resolver = pins['resolver_controllers']
    required_sdk = {'anchor.sh', 'frame_guard.py', 'launch.sh', 'measure.py', 'owned_control.py',
                    'phase.sh', 'prepare.sh', 'run.sh', 'source_freeze.py', 'stages.sh'}
    required_resolver = {'resolver_prepare.sh', 'resolver_launch.sh', 'resolver_run.sh',
                         'resolver_stages.sh', 'resolver_guard.py'}
    if set(sdk) != required_sdk or set(resolver) != required_resolver:
        raise ValueError('SDK exact10 and resolver exact5 must remain distinct')
    if {p.name for p in controller.iterdir()} != required_sdk | required_resolver:
        raise ValueError('controller source inventory must be exact SDK10 plus resolver5')
    for name, expected in resolver.items():
        authenticated_bytes(controller / name, expected)


class ModuleFixture:
    def __init__(self, module_file):
        source = Path(module_file).absolute()
        self.root = source.parents[3]
        if source.resolve(strict=True) != source or self.root != Path(__file__).resolve().parents[4]:
            raise ValueError('fixture must use its actual SDK source root')
        try:
            pins_raw = authenticated_bytes(PINS, PIN_SHA256)
        except ValueError as error:
            if str(error).startswith('fixture controller changed:'):
                raise ValueError('normal-entry resource pins changed') from error
            raise
        self.pins = json.loads(pins_raw)
        for relative, expected in self.pins['data'].items():
            if checksum(DATA / relative) != expected:
                raise ValueError('fixture data changed: ' + relative)
        for name, expected in self.pins['graph'].items():
            if checksum(RESOURCES / name) != expected:
                raise ValueError('saved original graph changed: ' + name)
        self.temporary = tempfile.TemporaryDirectory(
            prefix=source.stem + '-', dir=runtime_directory(self.root))
        self.run = Path(self.temporary.name)
        self.evidence = self.run.with_suffix('.fixture.json')
        self.closed = False
        self.mapping_output = None
        self.mapping_owned = []
        (self.run / 'scratch').mkdir()
        self.record = {'module': source.stem, 'source_root': str(self.root), 'run': str(self.run),
                       'exclusive': True, 'pins_sha256': PIN_SHA256, 'graph': self.pins['graph'],
                       'setup_complete': False, 'cleanup_complete': False}
        self.save()

    def save(self):
        self.evidence.write_text(json.dumps(self.record, sort_keys=True, indent=2) + '\n')

    def close(self):
        if self.closed:
            return
        try:
            self.release_mapping_anchor()
        finally:
            self.temporary.cleanup()
            self.closed = True
            self.record['cleanup_complete'] = not self.run.exists()
            self.save()

    def release_mapping_anchor(self):
        while self.mapping_owned:
            path = self.mapping_owned[-1]
            # 成功したmkdirの空directoryだけを戻し、非空・非所有の履歴は削除しない。
            path.rmdir()
            self.mapping_owned.pop()
            self.record.setdefault('mapping_removed', []).append(str(path))
        if self.mapping_output is not None:
            self.record['mapping_anchor_cleanup'] = not self.mapping_output.exists()

    def create_mapping_directory(self, path):
        path.mkdir()
        self.mapping_owned.append(path)
        self.record.setdefault('mapping_created', []).append(str(path))

    def prepare_mapping_anchor(self):
        from .. import acceptance, msrv_files
        output = self.root / acceptance.FUTURE
        frame = output / 'frame'
        msrv_files.safe(output.parent, directory=True)
        try:
            self.create_mapping_directory(output)
        except FileExistsError:
            msrv_files.safe(output, directory=True)
            msrv_files.safe(frame, directory=True)
            if acceptance.fixed(frame) != output:
                raise ValueError('fixture mapping output differs')
            # 借用はA.fixedの純粋なpath検査だけ。内容参照・seal・consume・cleanupはしない。
            self.record['mapping_anchor'] = str(output)
            self.record['mapping_borrowed'] = True
            return
        self.mapping_output = output
        try:
            self.create_mapping_directory(frame)
            msrv_files.safe(output, directory=True)
            if acceptance.fixed(frame) != output:
                raise ValueError('fixture mapping output differs')
        except BaseException:
            self.release_mapping_anchor()
            raise
        self.record['mapping_anchor'] = str(output)
        self.record['mapping_borrowed'] = False

    def prepare_tiny_child(self):
        source = self.root / SDK / 'tiny_process.py'
        self.tiny_process = self.run / 'tiny_process.py'
        shutil.copyfile(source, self.tiny_process)
        self.record['tiny_process_sha256'] = checksum(self.tiny_process)
        if self.record['tiny_process_sha256'] != checksum(source):
            raise ValueError('tiny fixture child bytes differ')

    def prepare_guard(self):
        source_sdk = self.root / SDK
        controller = source_sdk / 'controller'
        require_controller_inventory(controller, self.pins)
        for name, expected in self.pins['controllers'].items():
            if name != 'frame_guard.py':
                authenticated_bytes(controller / name, expected)
        guard = authenticated_guard(controller / 'frame_guard.py', self.pins['controllers']['frame_guard.py'])
        self.guard = guard
        self.guard_root = self.run / 'guard-root'

        def copy(source, target):
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)

        # guardの固定閉包だけを複写し、実source rootの変更を避ける。
        inputs = set(source_sdk.rglob('*.py'))
        for directory in ('contracts', 'test_resources'):
            inputs.update(p for p in (source_sdk / directory).rglob('*') if p.is_file())
        contract = C.load_contract()
        manifests = authenticated_manifest17()
        for source in sorted(inputs):
            checksum(source)
            copy(source, self.guard_root / source.relative_to(self.root))
        for relative, raw in manifests.items():
            target = self.guard_root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(raw)
        for relative, item in self.pins['legacy'].items():
            if relative == 'Cargo.lock':
                # 旧graphとlegacyのpin一致を必須とし、現lockの混入を避ける。
                if item['sha256'] != self.pins['graph']['after.toml']:
                    raise ValueError('legacy lock and saved graph pins differ')
                source = RESOURCES / 'after.toml'
            elif relative in {
                'tools/katana-authoring-oracle/Cargo.lock',
                'tools/katana-authoring-oracle/history/Cargo.lock',
                'tools/katana-authoring-oracle/history-locked/Cargo.lock',
            }:
                source = RESOURCES / 'normal-entry-v7' / relative
            else:
                source = DATA / item['data'] if 'data' in item else self.root / item['source']
            if checksum(source) != item['sha256']:
                raise ValueError('original legacy fixture changed: ' + relative)
            target = self.guard_root / relative
            if not target.exists():
                copy(source, target)
            elif checksum(target) != item['sha256']:
                raise ValueError('guard fixture source collision: ' + relative)
        from .. import acceptance
        self.output = self.guard_root / acceptance.FUTURE
        self.frame = self.output / 'frame'
        for directory in (self.output / 'controller', self.frame / 'controller'):
            for name in self.pins['controllers']:
                copy(controller / name, directory / name)
        for name in guard.FRAME_INPUTS:
            copy(DATA / ('frame/' + name + '.data'), self.frame / name)
        guard.seal_frame(self.frame, self.guard_root)
        verified = guard.verify(self.frame, self.guard_root)
        self.record['guard'] = {'source': str(controller / 'frame_guard.py'),
                                'controllers': self.pins['controllers'],
                                'verified_files': len(verified),
                                'source17': contract['manifest17_after'],
                                'frame_inputs': {n: checksum(self.frame / n) for n in guard.FRAME_INPUTS}}


def module_fixture(module_file, *, guard=False, tiny_child=False):
    fixture = ModuleFixture(module_file)
    unittest.addModuleCleanup(fixture.close)
    if guard:
        fixture.prepare_guard()
        fixture.prepare_mapping_anchor()
    if tiny_child:
        fixture.prepare_tiny_child()
    fixture.record['setup_complete'] = True
    fixture.save()
    return fixture
