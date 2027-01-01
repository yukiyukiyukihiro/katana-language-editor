"""Private closed image values; no filesystem or native execution."""

from .contract import keys, require

U64 = 18446744073709551615
INGEST = dict(image_save_directory="images", image_name_format="fixed",
              create_directory_if_not_exists=True, opaque=[1],
              show_confirmation_dialog=dict(opaque=True))
LITERAL = "![](images/fixed.jpg)"


def uint(value, maximum=U64):
    require(type(value) is int and 0 <= value <= maximum, "invalid image uint")
    return value


def exact(value, expected):
    require(type(value) is type(expected), "image value type mismatch")
    if type(expected) is dict:
        keys(value, expected)
        for key in expected:
            exact(value[key], expected[key])
    elif type(expected) is list:
        require(len(value) == len(expected), "image array length mismatch")
        for actual, wanted in zip(value, expected):
            exact(actual, wanted)
    else:
        require(value == expected, "image value mismatch")


def byte_array(value):
    require(type(value) is list, "image bytes must be array")
    for item in value:
        uint(item, 255)
    return bytes(value)


def document(value):
    keys(value, ("text", "anchor", "focus", "revision", "read_only", "dirty", "undo_len", "redo_len"))
    require(type(value["text"]) is str, "image text must be string")
    try:
        encoded = value["text"].encode("utf-8")
    except UnicodeError as error:
        raise ValueError("invalid image UTF-8") from error
    boundaries = {0}
    offset = 0
    for character in value["text"]:
        offset += len(character.encode("utf-8"))
        boundaries.add(offset)
    for key in ("anchor", "focus"):
        require(uint(value[key]) <= len(encoded) and value[key] in boundaries,
                "image selection not UTF-8 byte boundary")
    for key in ("revision", "undo_len", "redo_len"):
        uint(value[key])
    for key in ("read_only", "dirty"):
        require(type(value[key]) is bool, "image document flag must be boolean")


def documents(before, after, insert):
    document(before)
    document(after)
    expected = dict(text="abc", anchor=0, focus=3, revision=before["revision"],
                    read_only=False, dirty=False, undo_len=0, redo_len=0)
    exact(before, expected)
    if insert:
        expected.update(text=LITERAL, anchor=len(LITERAL.encode("utf-8")),
                        focus=len(LITERAL.encode("utf-8")), revision=before["revision"] + 1,
                        dirty=True, undo_len=1)
    exact(after, expected)


def settings(value):
    exact(value, dict(ingest_before=INGEST, ingest_after=INGEST,
                      opaque_before=[7, "keep"], opaque_after=[7, "keep"]))
