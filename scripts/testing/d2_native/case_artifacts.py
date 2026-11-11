"""Pure exact artifact member/byte binding, after authenticated archive decoding."""

from .contract import require
from .native_cases import CASES


def validate(files, expected):
    paths = {case["child_path"] for case in CASES}
    require(paths <= set(expected) and "receipt.json" in expected, "both child leaves required")
    require(set(files) == set(expected), "artifact member domain mismatch")
    require(all(type(files[path]) is bytes and files[path] == value for path, value in expected.items()),
            "artifact evidence bytes mismatch")
