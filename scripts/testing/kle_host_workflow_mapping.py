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
    mapping = verified_mapping(Path(inputs.MAPPING_PATH), inputs.checked_in_mapping())
    stage_review(collection, review, mapping)


def stage_review(collection, review, mapping):
    review.mkdir(exist_ok=False)
    accepted = False
    try:
        with (review / inputs.MAPPING_NAME).open("xb") as output:
            output.write(mapping)
        for name in inputs.REVIEWED_MEMBERS - {inputs.MAPPING_NAME}:
            path = collection / name
            require(path.is_file() and not path.is_symlink() and path.stat().st_size,
                    f"missing or invalid reviewed source input: {name}")
            shutil.copyfile(path, review / name)
        args = inputs.input_args(review)
        inputs.closure("validate-total-mapping", *args)
        accepted = True
    finally:
        if not accepted:
            shutil.rmtree(review)


def verified_mapping(path, checked_in):
    require(path.is_file() and not path.is_symlink(), "missing or invalid working mapping")
    raw = path.read_bytes()
    require(raw == checked_in, "working mapping differs from HEAD")
    return raw


def validate_raw(root):
    paths = [root / "source-collection" / name
             for name in inputs.REVIEWED_MEMBERS - {inputs.MAPPING_NAME}]
    paths.append(root / "generic-interaction-annotation-catalog.json")
    for path in paths:
        require(path.is_file() and not path.is_symlink() and path.stat().st_size,
                f"missing or invalid source mapping input: {path}")


if __name__ == "__main__":
    main()
