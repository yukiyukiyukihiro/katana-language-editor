"""Ownership and borrowing lifecycle for normal-entry fixture directories."""

import json
from pathlib import Path
import tempfile

from .msrv_fixtures import runtime_directory


class DirectoryFixture:
    def initialize(self, source, pins):
        self.temporary = tempfile.TemporaryDirectory(
            prefix=source.stem + '-', dir=runtime_directory(self.root))
        self.run = Path(self.temporary.name)
        self.evidence = self.run.with_suffix('.fixture.json')
        self.closed = False
        self.mapping_output = None
        self.mapping_owned = []
        (self.run / 'scratch').mkdir()
        self.record = {'module': source.stem, 'source_root': str(self.root), 'run': str(self.run),
                       'exclusive': True, 'pins_sha256': self.pin_sha256, 'graph': pins['graph'],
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
