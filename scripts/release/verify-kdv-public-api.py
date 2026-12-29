#!/usr/bin/env python3
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from verify_kdv_public_api_support import (
    active_library_package,
    active_library_packages,
    check_consumer,
    editor_types_package,
    write_consumer,
)


def parse_required_api(value: str) -> tuple[str, str]:
    module, separator, function = value.partition(":")
    supported_modules = {"strings", "locale", "settings"}
    if separator != ":" or not module or not function or module not in supported_modules:
        raise argparse.ArgumentTypeError(
            "required API must be one of strings:<function>, locale:<function>, settings:<function>"
        )
    return module, function


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--source", type=Path)
    parser.add_argument("--module", choices=("strings", "locale", "settings"))
    parser.add_argument("--function")
    parser.add_argument("--required-api", action="append", type=parse_required_api, default=[])
    parser.add_argument("--report-missing", action="store_true")
    args = parser.parse_args()
    if bool(args.module) != bool(args.function):
        parser.error("--module and --function must be specified together")
    if args.required_api and args.module:
        parser.error("--required-api cannot be combined with --module/--function")
    if not args.required_api and not args.module:
        parser.error("one or more --required-api values or --module/--function is required")
    required_apis = args.required_api or [(args.module, args.function)]

    metadata = subprocess.run(
        [
            "cargo",
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--manifest-path",
            str(args.manifest),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if metadata.returncode != 0:
        return metadata.returncode
    resolved_metadata = json.loads(metadata.stdout)
    if args.source is None:
        packages = active_library_packages(resolved_metadata)
    else:
        package = active_library_package(resolved_metadata, args.source.resolve())
        packages = [] if package is None else [package]

    failures: list[subprocess.CompletedProcess[str]] = []
    package_results: list[list[bool]] = []
    for package in packages:
        editor_types = editor_types_package(resolved_metadata, package)
        if editor_types is None:
            continue
        with tempfile.TemporaryDirectory(prefix="kle-kdv-api-audit-") as directory:
            root = Path(directory)
            try:
                consumer_manifest = write_consumer(
                    root, package, editor_types, required_apis
                )
            except ValueError:
                continue
            result = check_consumer(consumer_manifest)
            if result.returncode == 0:
                return 0
            failures.append(result)
            if args.report_missing:
                api_results = []
                for required_api in required_apis:
                    with tempfile.TemporaryDirectory(prefix="kle-kdv-api-probe-") as probe_directory:
                        probe_manifest = write_consumer(
                            Path(probe_directory), package, editor_types, [required_api]
                        )
                        probe = check_consumer(probe_manifest)
                    api_results.append(probe.returncode == 0)
                package_results.append(api_results)

    if args.report_missing:
        api_results = max(package_results, key=sum) if package_results else [False] * len(required_apis)
        if package_results and all(api_results):
            print(
                "The atomic API check failed, but individual API probes found no missing API.",
                file=sys.stderr,
            )
            return 2
        for (module, function), available in zip(required_apis, api_results, strict=True):
            if not available:
                print(f"missing_required_api={module}:{function}")
        return 0

    for result in failures:
        print(result.stdout, end="")
        print(result.stderr, end="", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
