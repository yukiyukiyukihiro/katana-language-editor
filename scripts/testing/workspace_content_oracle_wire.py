"""Strict response validation for the private workspace-search wire format."""

import json
import sys
from collections.abc import Sequence

SCHEMA = "kle.workspace-content-comparison.v1"
MAX_RESPONSE_BYTES = 8 * 1024 * 1024
MAX_USIZE = 2 * sys.maxsize + 1
_TOP_KEYS = {"schema", "role", "status", "hits", "unreadable"}
_HIT_KEYS = {"relative_path", "line_index", "start_byte", "end_byte", "snippet"}
_UNREADABLE_KEYS = {"relative_path", "error_kind"}


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def _reject_constant(value):
    raise ValueError(f"non-finite JSON number: {value}")


def _path(value, candidates):
    if (not isinstance(value, str) or not value or "\\" in value or ":" in value
            or any(ord(character) < 32 or ord(character) == 127 for character in value)):
        raise ValueError("invalid relative path")
    try:
        value.encode("utf-8", "strict")
    except UnicodeError as exc:
        raise ValueError("path is not valid Unicode") from exc
    parts = value.split("/")
    if value.startswith("/") or any(part in ("", ".", "..") for part in parts):
        raise ValueError("invalid relative path components")
    if value not in candidates:
        raise ValueError("path is not a candidate")


def validate_response(data: bytes, expected_role: str,
                      candidate_files: Sequence[str], limit: int) -> dict:
    if type(data) is not bytes or len(data) > MAX_RESPONSE_BYTES:
        raise ValueError("response must be bytes no larger than 8 MiB")
    if expected_role not in ("reference", "consumer"):
        raise ValueError("invalid expected role")
    if type(limit) is not int or limit < 0 or limit > MAX_USIZE:
        raise ValueError("invalid hit limit")
    try:
        text = data.decode("utf-8", "strict")
        response = json.loads(text, object_pairs_hook=_unique_object,
                              parse_constant=_reject_constant)
    except (UnicodeError, json.JSONDecodeError, RecursionError) as exc:
        raise ValueError("invalid UTF-8 JSON response") from exc
    if type(response) is not dict or set(response) != _TOP_KEYS:
        raise ValueError("response must contain exactly the five required fields")
    if response["schema"] != SCHEMA or response["role"] != expected_role:
        raise ValueError("schema or role mismatch")
    status = response["status"]
    if expected_role == "reference":
        if status != "ok":
            raise ValueError("reference status must be ok")
    elif status not in ("ok", "invalid_regex"):
        raise ValueError("invalid consumer status")
    hits, unreadable = response["hits"], response["unreadable"]
    if type(hits) is not list or type(unreadable) is not list or len(hits) > limit:
        raise ValueError("hits/unreadable must be arrays and hits must respect limit")
    if (expected_role == "reference" and unreadable) or (
            status == "invalid_regex" and (hits or unreadable)):
        raise ValueError("status does not permit these results")
    for hit in hits:
        if type(hit) is not dict or set(hit) != _HIT_KEYS:
            raise ValueError("invalid hit fields")
        _path(hit["relative_path"], candidate_files)
        for key in ("line_index", "start_byte", "end_byte"):
            value = hit[key]
            if type(value) is not int or value < 0 or value > MAX_USIZE:
                raise ValueError(f"invalid {key}")
        snippet = hit["snippet"]
        if not isinstance(snippet, str):
            raise ValueError("snippet must be text")
        try:
            encoded = snippet.encode("utf-8", "strict")
        except UnicodeError as exc:
            raise ValueError("snippet is not valid Unicode") from exc
        start, end = hit["start_byte"], hit["end_byte"]
        if start > end or end > len(encoded):
            raise ValueError("hit byte range is out of bounds")
        try:
            encoded[:start].decode("utf-8", "strict")
            encoded[:end].decode("utf-8", "strict")
        except UnicodeError as exc:
            raise ValueError("hit byte range splits a UTF-8 character") from exc
    for item in unreadable:
        if type(item) is not dict or set(item) != _UNREADABLE_KEYS:
            raise ValueError("invalid unreadable fields")
        _path(item["relative_path"], candidate_files)
        kind = item["error_kind"]
        if not isinstance(kind, str) or not kind or not kind.isascii() or not kind.isalpha():
            raise ValueError("error_kind must be nonempty ASCII alphabetic text")
    return response
