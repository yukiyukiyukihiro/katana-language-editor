"""HOST unit data only. No E2E, ownership, Cargo, registry, or provenance claim."""

import copy
import io
import importlib
import importlib.util
import marshal
import struct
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


class RawClosureTests(Files):
    def setUp(self):
        super().setUp()
        self.root = self.path / 'repo'
        self.engine = self.root / 'scripts/testing/git_object_sdk'
        self.engine.mkdir(parents=True)
        self.file('repo/scripts/__init__.py', b'state = "source-scripts"\n')
        self.file('repo/scripts/testing/__init__.py', b'state = "source-testing"\n')
        self.file('repo/scripts/testing/git_object_sdk/__init__.py', b'state = "source-sdk"\n')
        self.file('repo/scripts/testing/git_object_sdk/msrv_adapter.py', b'state = "source-adapter"\n')
        self.file('repo/scripts/testing/git_object_sdk/owned_helper.py', b'state = "source-owned"\n')
        self.file('repo/scripts/testing/git_object_sdk/prefixedsupport/normal_entry_fixtures.py',
                  (POST / 'prefixedsupport/normal_entry_fixtures.py').read_bytes())
        paths = list(self.engine.rglob('*.py')) + [self.root / 'scripts/__init__.py', self.root / 'scripts/testing/__init__.py']
        hashes = {str(p): G.sha(p.read_bytes()) for p in paths}
        self.scope = types.SimpleNamespace(review={'implementation_files': hashes}, freeze_value={'source_files': hashes.copy()})
        self.saved = {n: m for n, m in sys.modules.items() if n == 'scripts' or n.startswith('scripts.')}
        for n in self.saved:
            del sys.modules[n]
        self.finders = list(sys.meta_path)
        self.addCleanup(self.restore)
        for p in (patch.object(G, 'ROOT', self.root), patch.object(G, 'ENGINE', self.engine),
                  patch.object(G, '_retained_imports', None)):
            p.start()
            self.addCleanup(p.stop)

    def restore(self):
        sys.meta_path[:] = self.finders
        for n in list(sys.modules):
            if n == 'scripts' or n.startswith('scripts.'):
                del sys.modules[n]
        sys.modules.update(self.saved)

    def cache(self, path, unchecked=False):
        code = compile('raise AssertionError("BAD CACHE EXECUTED")', str(path), 'exec')
        info = path.stat()
        header = importlib.util.MAGIC_NUMBER + (struct.pack('<I', 1) + b'X' * 8 if unchecked else
                                              struct.pack('<III', 0, int(info.st_mtime), info.st_size))
        cache = Path(importlib.util.cache_from_source(str(path)))
        cache.parent.mkdir(exist_ok=True)
        cache.write_bytes(header + marshal.dumps(code))

    def check_cache(self, relative, unchecked):
        self.cache(self.root / relative, unchecked)
        G.install_retained_imports(self.scope)
        adapter = importlib.import_module('scripts.testing.git_object_sdk.msrv_adapter')
        helper = importlib.import_module('scripts.testing.git_object_sdk.owned_helper')
        self.assertEqual(adapter.state, 'source-adapter')
        self.assertEqual(helper.state, 'source-owned')
        self.assertEqual(sys.modules['scripts'].state, 'source-scripts')
        self.assertEqual(sys.modules['scripts.testing'].state, 'source-testing')
        self.assertEqual(sys.modules['scripts.testing.git_object_sdk'].state, 'source-sdk')

    def test_F1_timestamp_badpyc(self):
        self.check_cache('scripts/testing/git_object_sdk/msrv_adapter.py', False)

    def test_F1_uncheckedhash_badpyc(self):
        self.check_cache('scripts/testing/git_object_sdk/msrv_adapter.py', True)

    def test_F1_cache_initializer(self):
        self.check_cache('scripts/__init__.py', True)

    def test_F1_sdk_initializer(self):
        self.check_cache('scripts/testing/git_object_sdk/__init__.py', False)

    def test_F1_owned_helper_cache(self):
        self.check_cache('scripts/testing/git_object_sdk/owned_helper.py', True)

    def test_F1_all_authenticated_before_initializer(self):
        (self.engine / 'owned_helper.py').write_bytes(b'raise AssertionError("UNAUTHENTICATED")\n')
        with self.assertRaises(ValueError):
            G.install_retained_imports(self.scope)
        self.assertNotIn('scripts', sys.modules)

    def test_F1_retained_raw_not_second_path_import(self):
        G.install_retained_imports(self.scope)
        (self.engine / 'owned_helper.py').write_bytes(b'raise AssertionError("SECOND READ")\n')
        self.assertEqual(importlib.import_module('scripts.testing.git_object_sdk.owned_helper').state, 'source-owned')

    def test_F1_preloaded_module_rejected(self):
        sys.modules['scripts'] = types.ModuleType('scripts')
        with self.assertRaises(ValueError):
            G.install_retained_imports(self.scope)

    def test_F1_unreviewed_initializer_rejected(self):
        del self.scope.review['implementation_files'][str(self.root / 'scripts/__init__.py')]
        with self.assertRaises(ValueError):
            G.install_retained_imports(self.scope)

    def test_F1_real_adapter_relative_io_closure_uses_retained_raw(self):
        for name in ('msrv_adapter.py', 'msrv_files.py', 'msrv_capture_io.py'):
            path = self.engine / name
            source = POST / name if (POST / name).is_file() else SOURCE / name
            path.write_bytes(source.read_bytes())
            digest = G.sha(path.read_bytes())
            self.scope.review['implementation_files'][str(path)] = digest
            self.scope.freeze_value['source_files'][str(path)] = digest
        self.cache(self.engine / 'msrv_files.py', True)
        self.cache(self.engine / 'msrv_capture_io.py', False)
        self.scope.verify_sources_configs_plan = lambda: None
        adapter, io = G.import_adapter(self.scope)
        self.assertTrue(hasattr(adapter, 'ResolverResourceAdapter'))
        self.assertTrue(callable(io._capture_process))
        self.assertEqual(sys.modules['scripts.testing.git_object_sdk.msrv_files'].__file__, str(self.engine / 'msrv_files.py'))
