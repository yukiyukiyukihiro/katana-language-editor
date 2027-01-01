"""現行モジュールと比較原本の変更を実ファイルで検出する。"""

from pathlib import Path
import shutil
import tempfile
import unittest

from .prefixedsupport.builder_sources import BUILDER, builder_sources
from .prefixedsupport.normal_entry_fixtures import authenticated_guard
from .prefixedsupport.relevant_git_history import resource, source_members
from .prefixedsupport.relevant_git_scope_fixtures import inputs
from .prefixedsupport.resolver_sources import GUARD_SHA, SCOPE


class RetainedSourceTests(unittest.TestCase):
    def setUp(self):
        self.source, self.data, self.pins = inputs(__file__)
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.sdk = Path(temp.name).resolve() / 'git_object_sdk'
        self.sdk.mkdir()

    def changed(self, path, verify, reason):
        original = path.read_bytes()
        path.write_bytes(b'!' + original[1:])
        try:
            with self.assertRaisesRegex(ValueError, reason):
                verify()
        finally:
            path.write_bytes(original)

    def controller(self):
        folder = self.sdk / 'controller'
        folder.mkdir()
        path = folder / 'resolver_guard.py'
        shutil.copyfile(self.source / 'controller' / path.name, path)
        shutil.copytree(self.source / 'resolver_sections', self.sdk / 'resolver_sections')
        return path

    def test_controller_rejects_changed_section_before_execution(self):
        path = self.controller()

        def load():
            return authenticated_guard(path, GUARD_SHA)

        self.assertEqual(len(load().CONTROLLERS), 15)
        for part in (self.sdk / 'resolver_sections').iterdir():
            self.changed(part, load, 'resolver section changed')

    def test_controller_requires_exact_inventory(self):
        path = self.controller()
        part = self.sdk / 'resolver_sections' / 'scope.py'
        part.rename(part.with_name('extra.py'))
        with self.assertRaisesRegex(ValueError, 'resolver section inventory'):
            authenticated_guard(path, GUARD_SHA)
        shutil.copyfile(self.source / 'resolver_sections' / part.name, part)
        with self.assertRaisesRegex(ValueError, 'resolver section inventory'):
            authenticated_guard(path, GUARD_SHA)

    def test_git_helper_rejects_each_changed_input_before_compilation(self):
        guard = authenticated_guard(self.controller(), GUARD_SHA)
        guard.ENGINE = self.sdk
        for name, _, _ in SCOPE:
            shutil.copyfile(self.source / name, self.sdk / name)
        self.assertTrue(callable(guard._git_scope_helper().inventory))
        for name, _, _ in SCOPE:
            self.changed(self.sdk / name, guard._git_scope_helper, 'unreviewed resolver Git helper')

    def test_builder_requires_both_member_and_original_digests(self):
        for name in BUILDER:
            shutil.copyfile(self.source / name, self.sdk / name)
        expected = self.pins['installed']['resolver_frame_builder.py']
        self.assertEqual(len(builder_sources(self.sdk, expected)), len(BUILDER))
        for name in BUILDER:
            self.changed(self.sdk / name, lambda: builder_sources(self.sdk, expected),
                         'fixture controller changed')
        with self.assertRaisesRegex(ValueError, 'differs from original'):
            builder_sources(self.sdk, '0' * 64)

    def test_both_git_versions_require_all_original_parts(self):
        for name, expected in self.pins['resources'].items():
            if not name.startswith(('preimage/', 'candidate/')):
                continue
            path = self.sdk / name
            for source in source_members(self.data / name):
                target = self.sdk / source.relative_to(self.data)
                target.parent.mkdir(exist_ok=True)
                shutil.copyfile(source, target)
            self.assertEqual(resource(path, expected), resource(self.data / name, expected))
            for part in source_members(path):
                self.changed(part, lambda: resource(path, expected), 'differs from original')
            path.unlink()
            with self.assertRaisesRegex(ValueError, 'invalid retained source member'):
                resource(path, expected)


if __name__ == '__main__':
    unittest.main()
