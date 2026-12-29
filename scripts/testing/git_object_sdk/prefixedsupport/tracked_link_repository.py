"""追跡済みリンクのコミット作成と実 Git の証跡検証。"""

import hashlib
import os
import shutil

from .relevant_git_repository import Repository, lock


class LinkRepository(Repository):
    def commit_links(self, links):
        checkout = self.row['checkout']
        for name, target in links.items():
            path = checkout / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.symlink_to(target)
        self.run_git(checkout, 'add', '.')
        self.run_git(checkout, 'commit', '-q', '-m', 'authenticated aliases')
        revision = self.run_git(checkout, 'rev-parse', 'HEAD').decode().strip()
        shutil.copytree(checkout / '.git/objects', self.row['database'] / 'objects', dirs_exist_ok=True)
        self.raw = lock(self.guard, ['git+https://github.com/lapce/floem?rev=' + revision[:12] + '#' + revision])
        return checkout

    def assert_proof(self, result, name, raw, target_name, mode):
        checkout = self.row['checkout']
        path, target = checkout / name, checkout / target_name
        alias = result['aliases'][str(path)]
        self.case.assertEqual(alias['raw_hex'], raw.encode().hex())
        self.case.assertEqual(alias['target'], str(target))
        self.case.assertEqual(alias['target_mode'], mode)
        self.case.assertEqual(alias['blob_oid'], self.run_git(checkout, 'rev-parse', 'HEAD:' + name).decode().strip())
        revision_path = 'HEAD:' + target_name if target_name else 'HEAD^{tree}'
        self.case.assertEqual(alias['target_oid'], self.run_git(checkout, 'rev-parse', revision_path).decode().strip())
        self.case.assertEqual(alias['link_identity'], self.scope.identity(path.lstat()))
        self.case.assertEqual(alias['target_identity'], self.scope.identity(target.lstat()))
        self.case.assertEqual(result['files'][str(path)], self.guard.sha(raw.encode()))
        self.case.assertEqual(result['identities'][str(path)], self.scope.identity(path.lstat()))
        self.case.assertEqual(result['sources'][0]['checkout'], str(checkout))
        self.case.assertEqual(result['sources'][0]['database'], str(self.row['database']))
        for location in ('admin', 'database'):
            for oid in (alias['blob_oid'], alias['target_oid']):
                self.case.assertIn(str(self.row[location] / 'objects' / oid[:2] / oid[2:]), result['files'])
        if mode == '040000':
            self.case.assertIn(str(target), result['directories'])
            self.case.assertFalse(any(p.startswith(str(path) + '/') for p in result['files']))
            rows = self.run_git(checkout, 'ls-tree', '-r', '-z', 'HEAD').split(b'\0')[:-1]
            for row in rows:
                metadata, name_bytes = row.split(b'\t', 1)
                file_mode, _kind, oid = metadata.split(b' ')
                file = checkout / os.fsdecode(name_bytes)
                if file_mode in (b'100644', b'100755') and file.is_relative_to(target):
                    data = file.read_bytes()
                    self.case.assertEqual(hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest().encode(), oid)
                    self.case.assertEqual(result['files'][str(file)], self.guard.sha(data))
                    self.case.assertEqual(result['identities'][str(file)], self.scope.identity(file.lstat()))
        else:
            self.case.assertEqual(result['files'][str(target)], self.guard.sha(target.read_bytes()))
            self.case.assertEqual(result['identities'][str(target)], self.scope.identity(target.lstat()))
