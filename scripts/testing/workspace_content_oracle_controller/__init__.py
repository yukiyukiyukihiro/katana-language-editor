"""Source-bound generation and private controller service commands."""

import argparse
from pathlib import Path

from .admission import issue
from .generate import generate, verify_generation
from .supervise import supervise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="operation", required=True)
    for name in ("generate", "verify", "supervise", "issue"):
        command = commands.add_parser(name)
        command.add_argument("--frame", required=True, type=Path)
        if name == "issue":
            command.add_argument("--controller-pid", required=True, type=int)
            command.add_argument("--stage-pgid", required=True, type=int)
            command.add_argument("--deadline", required=True, type=float)
            command.add_argument("--channel-fd", required=True, type=int)
    args = parser.parse_args()
    if args.operation == "generate":
        generate(args.frame)
    elif args.operation == "verify":
        verify_generation(args.frame)
    elif args.operation == "supervise":
        raise SystemExit(supervise(args.frame))
    else:
        issue(args.frame, args.controller_pid, args.stage_pgid, args.deadline, args.channel_fd)
