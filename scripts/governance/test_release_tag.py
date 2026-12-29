"""公開タグの再実行と衝突を実リポジトリで検査する。"""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "release" / "create-tag.sh"
TAG = "v0.1.0"


class ReleaseTagTests(unittest.TestCase):
    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.repo = Path(root.name)
        self.origin = self.repo / "origin.git"
        self.env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        self.env.update(TAG=TAG, GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
        self.git("init", "--bare", str(self.origin))
        self.git("init", "-b", "main")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.com")
        self.git("remote", "add", "origin", str(self.origin))
        self.git("commit", "--allow-empty", "-m", "release")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, env=self.env, text=True,
                              capture_output=True, check=True).stdout.strip()

    def publish(self, success):
        result = subprocess.run(["bash", str(SCRIPT)], cwd=self.repo, env=self.env,
                                text=True, capture_output=True)
        self.assertEqual(result.returncode == 0, success, result.stderr)
        return result.stderr

    def remote(self):
        return self.git("ls-remote", "--refs", "origin", f"refs/tags/{TAG}")

    def test_tag_is_annotated_and_idempotent_even_in_a_fresh_checkout(self):
        self.publish(True)
        initial = self.remote()
        self.assertEqual(initial, self.git("rev-parse", TAG) + "\trefs/tags/" + TAG)
        self.assertEqual(self.git("cat-file", "-t", TAG), "tag")
        self.git("tag", "-d", TAG)
        self.publish(True)
        self.assertEqual(self.git("rev-parse", TAG + "^{commit}"), self.git("rev-parse", "HEAD"))
        self.assertEqual(self.remote(), initial)

    def test_other_commit_is_not_retagged(self):
        self.publish(True)
        initial = self.remote()
        self.git("commit", "--allow-empty", "-m", "another")
        self.assertIn("does not point to current HEAD", self.publish(False))
        self.assertEqual(self.remote(), initial)

    def test_conflicting_local_tag_is_not_overwritten(self):
        self.publish(True)
        initial = self.remote()
        self.git("tag", "-d", TAG)
        self.git("commit", "--allow-empty", "-m", "other local head")
        self.git("tag", TAG)
        self.publish(False)
        self.assertEqual(self.git("rev-parse", TAG), self.git("rev-parse", "HEAD"))
        self.assertEqual(self.remote(), initial)

    def test_local_only_is_not_published(self):
        self.git("tag", TAG)
        self.assertIn("not published", self.publish(False))
        self.assertFalse(self.remote())

    def test_unavailable_remote_is_not_tag_absence(self):
        self.git("remote", "set-url", "origin", str(self.repo / "missing.git"))
        self.publish(False)
        self.assertFalse(self.git("tag", "--list"))
