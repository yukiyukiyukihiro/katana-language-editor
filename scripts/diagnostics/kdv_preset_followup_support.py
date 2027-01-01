import importlib.util
import os
import shutil
import subprocess
import tempfile
from pathlib import Path
import sys

from kdv_repository_fixture import KdvRepositoryFixture


REPOSITORY_ROOT = Path(__file__).resolve().parents[2]
SCRIPT = REPOSITORY_ROOT / "scripts/release/prepare-kdv-preset-followup.sh"
API_CHECKER = REPOSITORY_ROOT / "scripts/release/verify-kdv-public-api.py"


def shell_bash() -> str:
    if os.name == "nt":
        git_bash = Path(os.environ.get("ProgramFiles", r"C:\\Program Files")) / "Git/bin/bash.exe"
        if git_bash.is_file():
            return str(git_bash)
    resolved = shutil.which("bash")
    if resolved is None:
        raise RuntimeError("bash is unavailable")
    return resolved


def load_api_checker():
    specification = importlib.util.spec_from_file_location("verify_kdv_public_api", API_CHECKER)
    if specification is None or specification.loader is None:
        raise RuntimeError("unable to load KDV public API checker")
    module = importlib.util.module_from_spec(specification)
    release_directory = str(API_CHECKER.parent)
    sys.path.insert(0, release_directory)
    try:
        specification.loader.exec_module(module)
        support = __import__("verify_kdv_public_api_support")
        module.editor_types_dependency_spec = support.editor_types_dependency_spec
    finally:
        sys.path.remove(release_directory)
    return module


class KdvPresetFollowupSupport(KdvRepositoryFixture):
    def run_followup(
        self, repository: Path, output: Path, *, without_rg: bool = False,
        caller_target: Path | None = None,
    ) -> str:
        environment = os.environ.copy()
        if caller_target is not None:
            environment["CARGO_TARGET_DIR"] = str(caller_target)
        command = [shell_bash(), str(SCRIPT), "v0.1.0", str(repository), str(output)]
        lockfile = repository / "Cargo.lock"
        lockfile_before = lockfile.read_bytes()
        if without_rg:
            with tempfile.TemporaryDirectory() as guard_directory:
                guard_log = Path(guard_directory) / "rg-invocations.log"
                guard = Path(guard_directory) / "rg"
                guard.write_text(
                    "#!/usr/bin/env sh\nprintf 'rg invoked\\n' >> \"${KLE_RG_GUARD_LOG}\"\nexit 97\n",
                    encoding="utf-8",
                )
                guard.chmod(0o755)
                environment["KLE_RG_GUARD_LOG"] = str(guard_log)
                environment["PATH"] = os.pathsep.join(
                    [guard_directory, environment.get("PATH", "")]
                )
                result = subprocess.run(
                    command, cwd=REPOSITORY_ROOT, text=True, capture_output=True, env=environment
                )
                self.assertFalse(guard_log.exists(), "the follow-up script must not invoke rg")
        else:
            result = subprocess.run(
                command, cwd=REPOSITORY_ROOT, text=True, capture_output=True, env=environment
            )
        if result.returncode != 0:
            self.fail(f"follow-up script failed:\n{result.stdout}\n{result.stderr}")
        self.assertEqual(lockfile.read_bytes(), lockfile_before)
        artifact = output.read_text(encoding="utf-8")
        return f"{artifact}\n## script stderr\n{result.stderr}"
