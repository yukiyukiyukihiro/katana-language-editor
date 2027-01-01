"""実 Git を使うテスト専用のリポジトリとロック入力。"""

import hashlib
import json
import subprocess
import uuid


def lock(guard, sources, registry=True):
    packages = [dict(name='tiny-' + str(i), version='1.0.0', source=source)
                for i, source in enumerate(sources)]
    if registry:
        packages.append(dict(name='resvg', version='0.47.0', source=guard.REGISTRY_SOURCE, checksum='a' * 64))
    return ('version = 4\n' + ''.join('[[package]]\n' + ''.join(
        name + ' = ' + json.dumps(value) + '\n' for name, value in package.items())
        for package in packages)).encode()


class Repository:
    def __init__(self, case, root, guard, scope):
        self.case, self.guard, self.scope = case, guard, scope
        self.root = root / (case._testMethodName + '-' + uuid.uuid4().hex)
        self.cache = self.root / 'cache'
        (self.cache / 'checkouts').mkdir(parents=True)
        (self.cache / 'db').mkdir()
        self.row = self.repository('floem', 'lapce')
        self.raw = lock(guard, [self.row['source']])

    def run_git(self, cwd, *args):
        result = subprocess.run(['/usr/bin/git', '-c', 'core.hooksPath=/dev/null', *args],
                                cwd=cwd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, timeout=3, check=False,
                                env={**self.scope.ENV, 'GIT_ALLOW_PROTOCOL': 'file', 'GIT_CONFIG_COUNT': '0',
                                     'GIT_AUTHOR_NAME': 'Fixture', 'GIT_AUTHOR_EMAIL': 'fixture@example.invalid',
                                     'GIT_COMMITTER_NAME': 'Fixture', 'GIT_COMMITTER_EMAIL': 'fixture@example.invalid',
                                     'GIT_AUTHOR_DATE': '2020-01-01T00:00:00+0000',
                                     'GIT_COMMITTER_DATE': '2020-01-01T00:00:00+0000'})
        self.case.assertEqual(result.returncode, 0, result.stderr.decode(errors='replace'))
        return result.stdout

    def repository(self, name, owner):
        origin = self.root / ('origin-' + name)
        origin.mkdir()
        self.run_git(origin, 'init', '-q', '--template=', '-b', 'master')
        (origin / 'Cargo.toml').write_bytes(b'[package]\nname="tiny"\nversion="1.0.0"\n')
        (origin / 'src').mkdir()
        (origin / 'src/lib.rs').write_bytes(b'pub fn fixture() {}\n')
        self.run_git(origin, 'add', '.')
        self.run_git(origin, 'commit', '-q', '-m', 'tiny fixture')
        revision = self.run_git(origin, 'rev-parse', 'HEAD').decode().strip()
        group = name + '-' + hashlib.sha256((owner + '/' + name).encode()).hexdigest()[:16]
        database = self.cache / 'db' / group
        self.run_git(self.root, 'clone', '-q', '--bare', '--no-hardlinks', str(origin), str(database))
        # Cargo db carries no upstream remote identity; lock full commit is the trust root.
        self.run_git(self.root, '--git-dir=' + str(database), 'config', '--remove-section', 'remote.origin')
        parent = self.cache / 'checkouts' / group
        parent.mkdir()
        checkout = parent / revision[:7]
        self.run_git(self.root, 'clone', '-q', '--no-hardlinks', str(database), str(checkout))
        self.run_git(checkout, 'config', 'remote.origin.url', database.as_uri())
        source = 'git+https://github.com/' + owner + '/' + name + '?rev=' + revision[:12] + '#' + revision
        return dict(checkout=checkout, database=database, admin=checkout / '.git',
                    group=group, commit=revision, source=source)

    def inventory(self, raw=None):
        return self.scope.inventory(self.raw if raw is None else raw, self.cache, self.guard)

    def reject(self, pattern=None):
        with self.case.assertRaises((ValueError, OSError, subprocess.SubprocessError)) as caught:
            self.inventory()
        if pattern:
            self.case.assertRegex(str(caught.exception), pattern)
