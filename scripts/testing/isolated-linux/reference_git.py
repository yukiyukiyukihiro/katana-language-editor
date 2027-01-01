"""固定参照の検証と複製に使う Git の環境を統一する。"""
import os
import subprocess


class SeedError(Exception):
    pass


def git_environment():
    environment = {
        key: value for key, value in os.environ.items() if not key.startswith("GIT_")
    }
    environment.update(
        {
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_CONFIG_SYSTEM": os.devnull,
            "GIT_TERMINAL_PROMPT": "0",
            "GIT_OPTIONAL_LOCKS": "0",
            "GIT_NO_REPLACE_OBJECTS": "1",
        }
    )
    return environment


def git(path, *arguments, check=True):
    command = [
        "git", "-c", "core.longpaths=true", "-c", f"safe.directory={path}",
        "-C", str(path), *arguments,
    ]
    result = subprocess.run(
        command,
        env=git_environment(),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if check and result.returncode:
        detail = result.stderr.strip() or result.stdout.strip()
        raise SeedError(f"git {arguments[0]} failed: {detail}")
    return result
