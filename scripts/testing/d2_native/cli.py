"""Fixed CLI surface; no arbitrary command, filter, runner, or target."""

import argparse
from pathlib import Path

from .contract import decimal, require


def positive_argument(text):
    try:
        return decimal(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(str(error)) from error


def arguments(argv=None):
    parser = argparse.ArgumentParser(allow_abbrev=False)
    modes = parser.add_subparsers(dest="mode", required=True)
    for name in ("base-tests", "coverage", "native", "verify-receipt"):
        sub = modes.add_parser(name, allow_abbrev=False)
        sub.add_argument("--receipt", type=Path, required=True)
        if name == "verify-receipt":
            sub.add_argument("--run-id", type=positive_argument, required=True)
            sub.add_argument("--run-attempt", type=positive_argument, required=True)
            sub.add_argument("--expected-sha", required=True)
            sub.add_argument("--in-job", action="store_true")
        else:
            sub.add_argument("--jobs", type=positive_argument, required=True)
            if name == "coverage":
                sub.add_argument("--fail-under-lines", type=positive_argument, required=True)
    result = parser.parse_args(argv)
    if result.mode == "native":
        require(result.jobs == 1, "native requires --jobs 1")
    if result.mode == "coverage":
        require(64 <= result.fail_under_lines <= 100, "coverage threshold must retain >=64")
    require(result.receipt.name == "receipt.json", "canonical receipt filename must be receipt.json")
    return result
