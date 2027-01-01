"""Exercise malformed synthetic evidence through the real B replay/parser path."""

import re

from .contract import HOST_TARGET, NATIVE, ROOT_TARGET, strict_json
from .d08_replay_fixtures import DIRECTORY, bundle, context, normal_rows, replace_raw, rows_for
from .d08_replay_raw import DARWIN, EXPECTED, LINUX, PREFIX, SYSTEMS, expected, raw, without_d08
from .execution import listed, replay_context
from .output import passed
from .native_cases import PAIRS


class ParserCases:
    def __init__(self, case):
        self.case = case

    def literal_table(self):
        table = strict_json((DIRECTORY.parent / "host_d08_capability.json").read_bytes())
        fixed = dict(linux=list(LINUX), macos=list(DARWIN), other_unix=list(LINUX), non_unix=[])
        self.case.assertEqual(table["expected_ids"], fixed)
        self.case.assertEqual([len(EXPECTED[s]) for s in SYSTEMS], [3, 3, 0])

    def positive(self, system):
        ctx = context(system)
        for scope in ("all", "host", "coverage"):
            compiled = listed(scope, raw(rows_for(ctx, scope, True), listing=True), 0, system)
            result = passed(raw(rows_for(ctx, scope, False)), 0, compiled)
            self.case.assertEqual({row for row in compiled if row[1].startswith(PREFIX)}, expected(system))
            self.case.assertEqual({row for row in result if row[1].startswith(PREFIX)}, expected(system))
        records, raws = bundle(ctx)
        self.case.assertEqual(replay_context(ctx, "base-tests", records, raws)[0], normal_rows(ctx))

    def changed(self, system, compiled, result):
        ctx = context(system, "coverage")
        records, raws = bundle(ctx)
        if system == "Darwin":
            compiled = set(compiled) | PAIRS
        replace_raw(records, raws, "coverage-list", raw(compiled, listing=True))
        replace_raw(records, raws, "coverage", raw(result))
        return replay_context(ctx, "coverage", records, raws)

    def missing(self, *, listing):
        for system in ("Linux", "Darwin"):
            rows = normal_rows(context(system))
            for item in sorted(expected(system)):
                compiled, result = (rows - {item}, rows) if listing else (rows, rows - {item})
                pattern = "D08 compiled" if listing else "executed IDs differ"
                with self.case.assertRaisesRegex(ValueError, pattern):
                    self.changed(system, compiled, result)

    def wrong_os(self):
        for system, foreign in (("Linux", "Darwin"), ("Darwin", "Linux"), ("Windows", "Linux")):
            rows = without_d08(normal_rows(context(system))) | expected(foreign)
            with self.case.assertRaisesRegex(ValueError, "D08 compiled"):
                self.changed(system, rows, rows)

    def wrong_binary(self):
        for system in ("Linux", "Darwin"):
            rows = normal_rows(context(system))
            for item in sorted(expected(system)):
                changed = rows - {item} | {("other_binary", item[1])}
                with self.case.assertRaisesRegex(ValueError, "D08 compiled"):
                    self.changed(system, changed, changed)

    def unknown_os(self):
        ctx = context("Linux", "coverage")
        value = raw(rows_for(ctx, "coverage", True), listing=True)
        for system in ("FreeBSD", "", "macOS"):
            with self.case.assertRaisesRegex(ValueError, "unknown D08 compile OS"):
                listed("coverage", value, 0, system)

    def unknown_id(self):
        for system in SYSTEMS:
            rows = normal_rows(context(system)) | {(HOST_TARGET, PREFIX + "unexpected_id")}
            with self.case.assertRaisesRegex(ValueError, "D08 compiled"):
                self.changed(system, rows, rows)

    def malformed(self, kind):
        ctx = context("Linux", "coverage")
        rows = normal_rows(ctx)
        item = sorted(expected("Linux"))[0]
        records, raws = bundle(ctx)
        label = "coverage-list" if kind in ("duplicate-list", "list-count") else "coverage"
        value = raw(list(rows) + [item], listing=label.endswith("-list")) if kind.startswith("duplicate") else None
        if kind == "list-count":
            value = re.sub(rb"(\d+) tests, 0 benchmarks", lambda m: str(int(m[1]) + 1).encode() + b" tests, 0 benchmarks", raw(rows, listing=True), count=1)
        if kind == "result-count":
            value = re.sub(rb"ok\. (\d+) passed", lambda m: b"ok. " + str(int(m[1]) + 1).encode() + b" passed", raw(rows), count=1)
        values = [raw(rows).replace((item[1] + " ... ok").encode(), (item[1] + " ... " + status).encode()) for status in ("FAILED", "ignored")] if kind == "non-ok" else [value]
        for value in values:
            replace_raw(records, raws, label, value)
            with self.case.assertRaises(ValueError):
                replay_context(ctx, "coverage", records, raws)

    def filtered(self):
        for system in ("Linux", "Darwin"):
            ctx = context(system, "coverage")
            for item in sorted(expected(system)):
                records, raws = bundle(ctx)
                replace_raw(records, raws, "coverage", raw(normal_rows(ctx) - {item}, filtered=1))
                with self.case.assertRaisesRegex(ValueError, "executed IDs differ"):
                    replay_context(ctx, "coverage", records, raws)

    def nonzero(self):
        ctx = context("Linux", "coverage")
        for label in ("coverage-list", "coverage"):
            for code in (1, -9, True):
                records, raws = bundle(ctx)
                next(r for r in records if r["label"] == label)["exit_code"] = code
                with self.case.assertRaisesRegex(ValueError, "actual process failed"):
                    replay_context(ctx, "coverage", records, raws)
        failed = raw({(ROOT_TARGET, NATIVE)}).replace(b" ... ok", b" ... FAILED")
        with self.case.assertRaisesRegex(ValueError, rf"actual process failed .*{NATIVE}"):
            passed(failed, 101, {(ROOT_TARGET, NATIVE)})
