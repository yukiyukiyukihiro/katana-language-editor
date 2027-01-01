#!/usr/bin/env python3
"""Batch SHA-256 input handling and byte-compatible git-state records."""

import os
import re
import subprocess
import sys

BATCH_SIZE = 128


def nul_paths(path):
    with open(path, "rb") as stream:
        data = stream.read()
    if data and not data.endswith(b"\0"):
        raise ValueError("NUL path list is unterminated")
    paths = data[:-1].split(b"\0") if data else []
    if any(not item or item == b"-" for item in paths):
        raise ValueError("empty path or literal '-' stdin path is forbidden")
    if len(set(paths)) != len(paths):
        raise ValueError("duplicate input path")
    return paths


def hash_fields(data, count):
    if not data.endswith(b"\n"):
        raise ValueError("native hash output has no final LF")
    lines = data[:-1].split(b"\n")
    if len(lines) != count or len(set(lines)) != len(lines):
        raise ValueError("native hash output count or duplicate record")
    fields = []
    for line in lines:
        field, separator, tail = line.partition(b" ")
        if (not re.fullmatch(rb"(?:\\)?[0-9a-f]{64}", field)
                or not separator or tail[:1] not in (b" ", b"*") or not tail[1:]):
            raise ValueError("unknown native hash record")
        fields.append(field)
    return fields


def native_batches(paths):
    seen_records = set()
    for offset in range(0, len(paths), BATCH_SIZE):
        batch = paths[offset : offset + BATCH_SIZE]
        result = subprocess.run(
            [b"shasum", b"-a", b"256", b"--", *batch],
            stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, check=False,
        )
        if result.returncode:
            raise subprocess.CalledProcessError(result.returncode, "shasum")
        fields = hash_fields(result.stdout, len(batch))
        records = result.stdout[:-1].split(b"\n")
        if seen_records.intersection(records):
            raise ValueError("duplicate native record across batches")
        seen_records.update(records)
        yield result.stdout, fields


def run_hash_batches(paths):
    for data, _ in native_batches(paths):
        sys.stdout.buffer.write(data)


def hash_list(path):
    paths = nul_paths(path)
    for item in paths:
        if not os.path.lexists(item):
            raise FileNotFoundError(os.fsdecode(item))
    run_hash_batches(paths)


def hash_source_list(path):
    paths = [item for item in nul_paths(path) if os.path.isfile(item)]
    run_hash_batches(paths)


def snapshot(paths_file, deleted_file, output_file):
    paths = nul_paths(paths_file)
    deleted = nul_paths(deleted_file)
    entries = [(path, "symlink" if os.path.islink(path) else
                "file" if os.path.isfile(path) else
                "directory" if os.path.isdir(path) else "other") for path in paths]
    regular = [path for path, kind in entries if kind == "file"]
    fields = (field for _, batch_fields in native_batches(regular) for field in batch_fields)
    with open(output_file, "wb") as output:
        for path, kind in entries:
            if kind == "symlink":
                output.write(b"symlink\0" + path + b"\0")
                result = subprocess.run([b"readlink", b"--", path], stdin=subprocess.DEVNULL,
                                        stdout=subprocess.PIPE, check=True)
                output.write(result.stdout + b"\0")
            elif kind == "file":
                output.write(b"file\0" + path + b"\0" + next(fields) + b"\0")
            elif kind == "directory":
                output.write(b"directory\0" + path + b"\0")
            else:
                output.write(b"other\0" + path + b"\0")
        for path in deleted:
            output.write(b"deleted-tracked\0" + path + b"\0")
        if next(fields, None) is not None:
            raise ValueError("unconsumed native hash field")


def main(argv):
    if len(argv) == 3 and argv[1] == "hash-list":
        hash_list(argv[2])
    elif len(argv) == 3 and argv[1] == "hash-source-list":
        hash_source_list(argv[2])
    elif len(argv) == 5 and argv[1] == "snapshot":
        snapshot(*argv[2:])
    else:
        raise ValueError("usage: source_freeze.py hash-list PATHS | hash-source-list PATHS | snapshot PATHS DELETED OUTPUT")


if __name__ == "__main__":
    try:
        main(sys.argv)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print(f"source freeze failed: {error}", file=sys.stderr)
        sys.exit(1)
