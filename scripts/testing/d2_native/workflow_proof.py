"""Fixed workflow/script source binding, never a receipt-selected command."""

import base64
import re

from .contract import require
from .source import digest

WORKFLOW = ".github/workflows/d2-native-acceptance.yml"
PROOF_FILES = (WORKFLOW, "scripts/testing/d2_checkout_provenance.py",
               *("scripts/testing/d2_native/" + name for name in
                 ("__init__.py", "provenance.py", "events.py", "source.py", "contract.py", "shapes.py")))


def validate_workflow(raw):
    text = raw.decode("utf-8", errors="strict")
    blocks = re.split(r"(?=^      - name: )", text, flags=re.MULTILINE)
    matches = [block for block in blocks if block.startswith("      - name: checkout-provenance\n")]
    require(len(matches) == 1, "missing/duplicate checkout-provenance source step")
    expected = ("      - name: checkout-provenance\n"
                "        id: checkout-provenance\n"
                "        run: python3 scripts/testing/d2_checkout_provenance.py")
    require(matches[0].rstrip() == expected, "provenance command/condition drift")
    checkout = [block for block in blocks if block.startswith("      - name: Checkout KLE\n")]
    require(len(checkout) == 1 and "ref: ${{ github.sha }}" in checkout[0] and
            "uses: actions/checkout@" in checkout[0], "fixed checkout source missing")
    location = text.index(expected)
    require(text.index(checkout[0]) < location, "provenance before checkout")
    for match in re.finditer(r"\bcargo\s+(?:test|llvm-cov)\b|d2_native_acceptance.py native", text):
        require(match.start() > location, "Cargo/native precedes provenance")


def contents(value, path, expected_digest):
    require(type(value) is dict and value.get("type") == "file" and value.get("path") == path and
            value.get("encoding") == "base64" and type(value.get("content")) is str,
            "invalid GitHub fixed-source response")
    raw = base64.b64decode(value["content"].replace("\n", ""), validate=True)
    require(digest(raw) == expected_digest, "authenticated workflow/script source drift")
    if path == WORKFLOW:
        validate_workflow(raw)
    return raw
