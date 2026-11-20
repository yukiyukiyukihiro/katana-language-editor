"""Stage the reviewed total mapping; never require a nonempty retained partition."""

import os
import shutil
import sys
from pathlib import Path

import kle_host_workflow_inputs as inputs
from d2_native.contract import decimal, require


def main():
    run_id = decimal(os.environ["SOURCE_CLOSURE_RUN_ID"])
    root = Path("target/source-closure") / str(run_id)
    validate_raw(root)
    if sys.argv[1:] == ["check-inputs"]:
        return
    require(not sys.argv[1:], "unknown mapping preparation operation")
    collection = root / "source-collection"
    review = root / "mapping-review"
    mapping = Path(inputs.MAPPING_PATH)
    require(mapping.read_bytes() == inputs.checked_in_mapping(), "working mapping differs from HEAD")
    review.mkdir(exist_ok=False)
    shutil.copyfile(mapping, review / inputs.MAPPING_NAME)
    for name in inputs.REVIEWED_MEMBERS - {inputs.MAPPING_NAME}:
        path = collection / name
        require(path.is_file() and not path.is_symlink() and path.stat().st_size,
                f"missing or invalid reviewed source input: {name}")
        shutil.copyfile(path, review / name)
    args = inputs.input_args(review)
    inputs.closure("validate-total-mapping", *args)


def validate_raw(root):
    paths = [root / "source-collection" / name
             for name in inputs.REVIEWED_MEMBERS - {inputs.MAPPING_NAME}]
    paths.append(root / "generic-interaction-annotation-catalog.json")
    for path in paths:
        require(path.is_file() and not path.is_symlink() and path.stat().st_size,
                f"missing or invalid source mapping input: {path}")


if __name__ == "__main__":
    main()
