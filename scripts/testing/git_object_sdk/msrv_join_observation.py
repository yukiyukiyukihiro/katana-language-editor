"""Validate captured paths, bytes, digests and registry checksum observations."""

import hashlib
from pathlib import Path
import re

from . import evidence as E


def path(value, directory=False, within=None):
    if not isinstance(value, str) or not value.startswith("/") or str(Path(value)) != value:
        raise ValueError("path must be absolute lexical canonical")
    result = Path(value)
    if ".." in result.parts or any(p.is_symlink() for p in (result, *result.parents)):
        raise ValueError("symlink/traversal path")
    if not (result.is_dir() if directory else result.is_file()):
        raise ValueError("missing regular file/directory")
    if within is not None and not result.is_relative_to(within):
        raise ValueError("output escaped exclusive child")
    return result


def digest(value):
    if not isinstance(value, str) or not re.fullmatch(r"[0-9a-f]{64}", value):
        raise ValueError("invalid observed SHA256")
    return value


def receipt(record):
    raw = path(record["path"]).read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest(record["sha256"]):
        raise ValueError("raw capture hash mismatch")
    return raw


def observed(capture, filename, before=False, child=None):
    filename = str(path(str(filename), within=child))
    checksum = E.sha(filename)
    if capture["files_after"].get(filename) != checksum:
        raise ValueError("missing/changed observed file hash")
    if before and capture["files_before"].get(filename) != checksum:
        raise ValueError("input changed/missing before hash")
    return checksum


def checksum_observation(capture, checksum_file, checksum, inventory):
    filename = str(checksum_file)
    observations = capture["checksum_observations"]
    if not isinstance(observations, dict):
        raise ValueError("missing checksum observations")
    record = observations[filename]
    if not isinstance(record, dict) or set(record) != {"before", "after"} or record["before"] != record["after"]:
        raise ValueError("checksum presence changed/missing phase")
    observation = record["after"]
    if not isinstance(observation, dict):
        raise ValueError("malformed checksum observation")
    if observation == {"state": "absent"}:
        if (any(p.is_symlink() for p in (checksum_file, *checksum_file.parents))
                or filename in capture["files_before"] or filename in capture["files_after"]):
            raise ValueError("checksum absence is symlink or observed file")
        try:
            checksum_file.lstat()
        except FileNotFoundError:
            return
        raise ValueError("checksum claimed absent but physically exists")
    if set(observation) != {"state", "sha256"} or observation["state"] != "present":
        raise ValueError("unsupported checksum observation")
    if observed(capture, checksum_file, before=True) != digest(observation["sha256"]):
        raise ValueError("checksum observation hash mismatch")
    checksums = E.read_json(checksum_file)
    if checksums != {"package": checksum, "files": inventory}:
        raise ValueError("registry extraction checksum inventory mismatch")
