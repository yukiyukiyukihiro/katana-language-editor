"""Reviewed selection only; callers cannot select arbitrary contracts."""

import hashlib
from pathlib import Path

from . import evidence

ACTIVE = "stack-v3"
EXPECTED_SHA256 = "87c5a81adfb191ea24a5db62cc41e46c601b1845cb877a915872b969316fdab1"
DATA_DIR = Path(__file__).resolve().parent / "contracts"


def load_contract():
    path = DATA_DIR / f"{ACTIVE}.json"
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != EXPECTED_SHA256:
        raise ValueError("fixed contract SHA mismatch")
    data = evidence.loads(raw)
    if data["schema"] != "kle-git-object-sdk-fixed-data-v3" or data["id"] != ACTIVE:
        raise ValueError("fixed contract identity mismatch")
    registry_raw = (DATA_DIR / data["registry_file"]).read_bytes()
    if hashlib.sha256(registry_raw).hexdigest() != data["registry_sha256"]:
        raise ValueError("fixed registry mapping SHA mismatch")
    expected = {name: {"archive": item["archive"], "sparse": item["sparse"]}
                for name, item in {**data["sdk"], **data["runtime"]}.items()}
    if evidence.loads(registry_raw) != expected:
        raise ValueError("fixed registry mapping disagreement")
    manifest_raw = (DATA_DIR / data["manifest_list"]).read_bytes()
    if hashlib.sha256(manifest_raw).hexdigest() != data["manifest_list_sha256"]:
        raise ValueError("fixed source17 list SHA mismatch")
    manifests = {}
    for line in manifest_raw.decode().splitlines():
        checksum, relative = line.split(None, 1)
        if relative in manifests:
            raise ValueError("duplicate source17 manifest")
        manifests[relative] = checksum
    if len(manifests) != 17 or manifests != data["manifest17_after"]:
        raise ValueError("source17 list/data disagreement")
    return data
