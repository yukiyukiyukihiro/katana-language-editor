"""親の仮想ファイル・実際の作成順・封印内容を検査する。"""

import contextlib
import io
from pathlib import Path
from unittest.mock import patch

from .builder_cases_review import parent_patch_values, prepare_parent_inputs, review_read


def check_preparation(self, BASE, B):
    g = self.g
    observed, binaries, state = prepare_parent_inputs(self, BASE, B)
    values, virtual_lexists = parent_patch_values(self, B, observed, binaries, state)
    original_lexists = B.os.path.lexists
    with contextlib.ExitStack() as stack:
        for target, name, value in values:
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
    self.assertEqual(review_read(self, g.OUT / 'prepare.complete'), b'prepared-unexecuted\n')
    self.assertNotIn(str(g.FRAME / 'resolver-consumed.json'), self.virtual)
    review = g.decode(review_read(self, g.FRAME / 'resolver-review.json'))
    self.assertEqual(len(review['implementation_files']) >= 15, True)
    freeze = g.decode(review_read(self, g.FRAME / 'resolver-freeze.json'))
    self.assertEqual(len(freeze['source17']), 17)
    self.assertEqual(len(freeze['controller_files']), 15)
    self.assertEqual(freeze['frame_id'], 'dependency-owned-resolver-attempt-01')
