import os
import shutil
import subprocess
from pathlib import Path


RUNNER = Path(__file__).with_name("run-isolated-linux.sh").resolve()
RUNNER_SUPPORT = Path(__file__).parent / "isolated-linux/runner-support.sh"
RUNNER_SUPPORT = RUNNER_SUPPORT.resolve()
ENTRYPOINT = RUNNER_SUPPORT.with_name("entrypoint.sh")
BASH = shutil.which("bash")


def run_runner(arguments, temporary):
    temp_path = Path(temporary)
    home = temp_path / "home"
    home.mkdir()
    cwd = temp_path / "cwd"
    cwd.mkdir()
    empty_path = temp_path / "empty-path"
    empty_path.mkdir()
    runner = temp_path / "scripts/testing/run-isolated-linux.sh"
    runner.parent.mkdir(parents=True)
    shutil.copy2(RUNNER, runner)
    before = sorted(path.relative_to(temp_path) for path in temp_path.rglob("*"))
    environment = {"PATH": str(empty_path), "HOME": str(home), "LC_ALL": "C"}
    system_root = os.environ.get("SYSTEMROOT") or os.environ.get("SystemRoot")
    if os.name == "nt" and system_root:
        environment["SYSTEMROOT"] = system_root

    result = subprocess.run(
        [BASH, str(runner), *arguments],
        cwd=cwd,
        env=environment,
        capture_output=True,
        text=True,
        check=False,
    )
    after = sorted(path.relative_to(temp_path) for path in temp_path.rglob("*"))
    return result, cwd, before, after
