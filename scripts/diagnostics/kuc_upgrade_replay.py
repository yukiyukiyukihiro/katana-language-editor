"""CLI boundary for the tracked KUC replay."""

import argparse
import os
import sys
from pathlib import Path

from kuc_upgrade_replay_core import *
from kuc_upgrade_replay_runner import run


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        target = owned_target(ROOT)
        with exclusive(ROOT / "tmp/verification/kuc-upgrade-replay") as lease:
            output = fresh_output(ROOT, args.output)
            cargo = [os.environ.get("RTK") or "rtk", "proxy", "cargo"]
            print(f"KUC upgrade replay evidence: {output}", flush=True)
            return 0 if run(ROOT, output, target, cargo, lease) else 1
    except (OSError, ValueError) as error:
        print(f"KUC upgrade replay: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
