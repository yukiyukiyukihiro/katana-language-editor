#!/usr/bin/env python3
"""Fixed D2 acceptance v2 entry; no arbitrary runner or command inputs."""

from pathlib import Path
import subprocess
import sys

from d2_native.cli import arguments
from d2_native.execution import execute
from d2_native.runtime import prepare
from d2_native.verification import verify_mode


def main(argv=None):
    args = arguments(argv)
    context = prepare(Path(__file__).resolve().parents[2], args)
    if args.mode == "verify-receipt":
        verify_mode(context)
    else:
        execute(context)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, RuntimeError, subprocess.SubprocessError) as error:
        print(f"D2 acceptance refused: {error}", file=sys.stderr)
        sys.exit(1)
