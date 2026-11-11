"""Original source/archive integrity assertions, without transport or execution."""

import io
from pathlib import Path
import zipfile

from .artifacts import archive_files
from .contract import REPO
from .receipt import FIELDS, SCHEMA, validate
from .source import digest, packed
from .test_support import SHA


def receipt_source_hash(case):
    value = dict.fromkeys(FIELDS)
    value.update(schema=SCHEMA, repo=REPO, checkout_sha=SHA,
                 source_manifest={"source.rs": "a" * 64}, source_sha256="b" * 64)
    with case.assertRaisesRegex(ValueError, "current source mismatch"):
        validate(value, Path("unused"), SHA, {"source.rs": "a" * 64}, {}, {})
    value["source_sha256"] = digest(packed(value["source_manifest"]))
    with case.assertRaisesRegex(ValueError, "current source mismatch"):
        validate(value, Path("unused"), SHA, {"source.rs": "c" * 64}, {}, {})


def archive_forged_bytes_and_paths(case):
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w") as archive:
        archive.writestr("../receipt.json", b"forged")
    raw = stream.getvalue()
    with case.assertRaisesRegex(ValueError, "unsafe artifact path"):
        archive_files(raw, {"digest": "sha256:" + digest(raw)})
    with case.assertRaisesRegex(ValueError, "digest mismatch"):
        archive_files(raw, {"digest": "sha256:" + "f" * 64})
