import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path


HELPER = Path(__file__).parent / "isolated-linux/reference_seed.py"


def run_git(path, *arguments):
    result = subprocess.run(
        ["git", "-C", str(path), *arguments],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull},
    )
    if result.returncode:
        raise AssertionError(
            f"fixture Git failed ({result.returncode}): {arguments!r}\n"
            f"{result.stdout}{result.stderr}"
        )
    return result.stdout.strip()


class SeedFixture:
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.source = self.root / "source"
        self.source.mkdir()
        run_git(self.source, "init", "--initial-branch=main")
        (self.source / "reference.txt").write_text("old snapshot\n", encoding="utf-8")
        run_git(self.source, "add", "reference.txt")
        self.commit("fixed source")
        self.revision = run_git(self.source, "rev-parse", "HEAD")
        self.tree = run_git(self.source, "rev-parse", "HEAD^{tree}")
        (self.source / "reference.txt").write_text("live snapshot\n", encoding="utf-8")
        run_git(self.source, "add", "reference.txt")
        self.commit("later source")
        (self.source / ".local-marker").write_text("must not be copied", encoding="utf-8")
        (self.source / "ignored.txt").write_text("ignored", encoding="utf-8")
        with (self.source / ".gitignore").open("a", encoding="utf-8") as ignored:
            ignored.write("ignored.txt\n")
        run_git(self.source, "config", "seed.test.marker", "source-local-config")
        self.manifest = self.root / "manifest.json"
        self.write_manifest()
        self.seed = self.root / "seed"

    def tearDown(self):
        self.temporary.cleanup()

    def commit(self, message):
        subprocess.run(
            [
                "git", "-C", str(self.source), "-c", "user.name=Seed Test",
                "-c", "user.email=seed@example.invalid", "-c", "commit.gpgsign=false",
                "commit", "-m", message,
            ],
            check=True,
            capture_output=True,
            text=True,
            env={**os.environ, "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull},
        )

    def write_manifest(self, schema="1", revision=None):
        self.manifest.write_text(
            json.dumps(
                {"schema_version": schema, "katana_revision": revision or self.revision}
            ),
            encoding="utf-8",
        )

    def invoke(self, operation, *arguments, environment=None):
        process_environment = os.environ.copy()
        if environment:
            process_environment.update(environment)
        return subprocess.run(
            [sys.executable, str(HELPER), operation, "--manifest", str(self.manifest), *map(str, arguments)],
            capture_output=True,
            text=True,
            check=False,
            env=process_environment,
        )

    def materialize(self, destination=None):
        return self.invoke(
            "materialize", "--source", self.source,
            "--destination", destination or self.seed,
        )

    def source_state(self):
        return (
            run_git(self.source, "status", "--porcelain", "--untracked-files=all"),
            run_git(self.source, "ls-files", "--stage"),
            run_git(self.source, "config", "--local", "--list"),
            run_git(self.source, "rev-parse", "HEAD"),
            (self.source / "reference.txt").read_bytes(),
            tuple(
                sorted(
                    str(path.relative_to(self.source))
                    for path in self.source.rglob("*")
                    if path.is_file() or path.is_symlink()
                )
            ),
        )
