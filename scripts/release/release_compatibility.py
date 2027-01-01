"""公開経路は警告ゼロ、非公開 Floem の既知の警告は原文を残して追跡する。"""

import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

from compatibility_graph import release_roots


CLEAN = "note: 0 dependencies had future-incompatible warnings"
WARNING = "warning: the following packages contain code that will be rejected by a future version of Rust: "
REPORT = re.compile(r"note: this report can be shown with `cargo report future-incompatibilities --id (\d+)`")
KNOWN = "The package `block v0.1.6` currently triggers the following future incompatibility lints:"


class FutureWarning(ValueError):
    """今回の報告が、追跡中の Floem 単独の警告に限定されていない。"""


def report_id(output):
    # cargo report の無指定実行は、今回警告がなくても古い報告を返す。
    lines = output.splitlines()
    summaries = [line for line in lines if line.startswith(WARNING)]
    ids = [match[1] for line in lines if (match := REPORT.fullmatch(line))]
    if lines.count(CLEAN) == 1 and not summaries and not ids:
        return None
    if len(summaries) != 1 or len(ids) != 1 or CLEAN in lines:
        raise ValueError("cannot identify this Cargo check's future incompatibility report")
    return ids[0]


def known_warning(output, report):
    lines = report.splitlines()
    packages = [line for line in lines if line.startswith("The package ")]
    warnings = [line for line in lines if line.startswith("> warning:")]
    return (
        WARNING + "block v0.1.6" in output.splitlines()
        and packages == [KNOWN]
        and warnings == ["> warning: static of uninhabited type"]
        and "> 64 |     static _NSConcreteStackBlock: Class;" in lines
        and "rust-lang/rust/issues/74840" in report
    )


def cargo(*args):
    command = ["cargo", *args, "--color", "never"]
    print("+", *command, flush=True)
    result = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, encoding="utf-8")
    print(result.stdout, end="", flush=True)
    result.check_returncode()
    return result.stdout


def check(selection, allow_floem):
    output = cargo("check", *selection, "--all-targets", "--locked", "--future-incompat-report")
    current = report_id(output)
    if current is None:
        return
    report = cargo("report", "future-incompatibilities", "--id", current)
    if not allow_floem or not known_warning(output, report):
        raise FutureWarning(f"unapproved future incompatibility in Cargo report {current}")
    print("DEFERRED: private Floem only; unresolved https://github.com/lapce/floem/issues/1086")


def verify():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--all-features"]
    ))
    lock = tomllib.loads(Path("Cargo.lock").read_text(encoding="utf-8"))
    roots, legacy = release_roots(metadata, lock)
    check(["--workspace"], legacy and sys.platform == "darwin")
    # 公開2クレートだけでなく、非公開の KUC ホストや検証ツールにも混入させない。
    check(["--all-features", *(arg for name in roots for arg in ("-p", name))], False)
    print(f"Non-Floem paths: {len(roots)} workspace members, zero future incompatibilities")


if __name__ == "__main__":
    try:
        verify()
    except FutureWarning as error:
        sys.exit(str(error))
    except (KeyError, TypeError, ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"dependency-check: {error}", file=sys.stderr)
        sys.exit(2)
