"""Original frame assertions, kept behind the unchanged 36-ID facade."""

from .contract import frames, strict_json
from .test_support import frame_fixture


def frame_positive(case):
    value = frame_fixture()
    case.assertEqual(frames(value), value)


def frame_boolean_integer_distinction(case):
    for key, value in (("effects", True), ("frame_index", False),
                       ("sentinel_verified", 1), ("selection_anchor", 3.0)):
        changed = frame_fixture()
        changed["frames"][0][key] = value
        with case.assertRaises(ValueError):
            frames(changed)


def frame_missing_extra_duplicate(case):
    for mode in ("missing", "extra"):
        value = frame_fixture()
        if mode == "missing":
            del value["frames"][0]["applied"]
        else:
            value["frames"][0]["clipboard_original"] = "forbidden"
        with case.assertRaises(ValueError):
            frames(value)
    with case.assertRaises(ValueError):
        strict_json('{"schema":1,"schema":2}')
    with case.assertRaises(ValueError):
        strict_json('{"value":NaN}')


def frame_count_order(case):
    for rows in ([], [frame_fixture()["frames"][0]], list(reversed(frame_fixture()["frames"]))):
        value = frame_fixture()
        value["frames"] = rows
        with case.assertRaises(ValueError):
            frames(value)


def frame_value_mismatch(case):
    for key, value in (("copy_verified", False), ("selected_text", "abc"),
                       ("selection_focus", 3), ("applied", 0), ("filesystem_unchanged", False)):
        changed = frame_fixture()
        changed["frames"][1][key] = value
        with case.assertRaises(ValueError):
            frames(changed)
