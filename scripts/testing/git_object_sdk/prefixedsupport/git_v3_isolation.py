"""設定の隔離と再検証。"""

import os
import sys

from .. import msrv_files as F, msrv_git_collect as C


def bad_numeric_localconfig_not_read_success(self):
    f, before = self.protected_config(False)
    initial = f.collect()
    self.assertEqual(initial, self.verify())
    self.no_leak(before)


def bad_numeric_include_not_read_success(self):
    f, before = self.protected_config(True)
    self.assertEqual(f.collect(), self.verify())
    self.no_leak(before)


def bad_numeric_localconfig_missing_object_raw_failure_no_leak(self):
    f, before = self.protected_config(False)
    (f.gitdir / "objects" / f.revision[:2] / f.revision[2:]).rename(self.path / "missing")
    with self.assertRaises(C.Pending) as raised:
        f.collect()
    self.assertEqual(raised.exception.kind, "object_unavailable")
    row = F.load(self.command())
    self.assertTrue(F.receipt(row["stderr"]))
    self.assertNotEqual(row["exit_code"], 0)
    self.no_leak(before)


def bad_numeric_include_missing_object_raw_failure_no_leak(self):
    f, before = self.protected_config(True)
    (f.gitdir / "objects" / f.revision[:2] / f.revision[2:]).rename(self.path / "missing")
    with self.assertRaises(C.Pending):
        f.collect()
    self.no_leak(before)
    self.assertTrue(F.receipt(F.load(self.command())["stderr"]))


def pure_no_spawn_write_and_same_complete_domain(self):
    f = self.fixture()
    initial = f.collect()
    before = F.inventory(F.tree_files(f.frame))
    active = [True]
    def guard(event, args):
        if active[0] and (event == "subprocess.Popen" or event.startswith("socket.")
                          or event == "open" and args[2] &
                          (os.O_WRONLY | os.O_RDWR | os.O_CREAT | os.O_TRUNC | os.O_APPEND)):
            raise AssertionError("pure revalidation attempted execution/write")
    sys.addaudithook(guard)
    try:
        self.assertEqual(initial, self.verify())
    finally:
        active[0] = False
    self.assertEqual(before, F.inventory(F.tree_files(f.frame)))
    self.assertIn(str(self.receipt()), initial)
    self.assertTrue(any("/views/" in p for p in initial))
    self.assertTrue(any("/commands/" in p for p in initial))


def complete_domain_root_and_subpackage_marker(self):
    f = self.fixture(subpackage=True)
    marker = f.checkout / ".cargo-ok"
    marker.touch()
    initial = f.collect()
    self.assertEqual(initial, self.verify())
    self.assertIn(str(marker), initial)
