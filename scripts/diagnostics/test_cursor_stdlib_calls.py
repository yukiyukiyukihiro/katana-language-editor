import unittest

from cursor_stdlib_calls import authenticate_macro_call_sites


def span(line):
    return dict(start=dict(line=line, character=0), end=dict(line=line, character=10))


def item(name, line):
    return dict(name=name, uri="file:///rust-src/num.rs", selectionRange=span(line), range=span(line))


def call(target, line):
    location = span(line)
    return dict(to=target, fromRanges=[location],
                from_range_excerpts=[dict(range=location, text=target["name"])])


def hierarchy():
    first = item("rotate_left", 1)
    second = item("swap_bytes", 1)
    alternative = item("rotate_left", 3)
    expansion = dict(
        source=dict(source_sha256="macro-source"), expansion_sha256="expansion",
        declarations=[dict(name=name, signature_sha256=name) for name in ("rotate_left", "swap_bytes")],
    )
    return dict(
        boundaries=[
            dict(item=first, alternatives=[second], authenticated_macro_expansion=expansion),
            dict(item=alternative, authenticated_definition=dict(source_sha256="direct-source")),
        ],
        nodes=[dict(
            item=dict(name="caller"), source=dict(member="archive/src/caller.rs"),
            outgoing=dict(calls=[call(alternative, 6), call(second, 7), call(first, 6), call(first, 6)]),
        )],
    )


class MacroCallSiteTests(unittest.TestCase):
    def test_names_sharing_a_macro_location_stay_separate_and_alternatives_are_retained(self):
        report = hierarchy()
        authenticate_macro_call_sites(report)
        first, second = report["authenticated_macro_call_sites"]
        self.assertEqual(first["identifier"], "rotate_left")
        self.assertEqual(second["identifier"], "swap_bytes")
        self.assertEqual(len(first["observed_targets"]), 2)
        self.assertEqual(first["observed_targets"][0]["authenticated_macro_declaration"]["declaration"]["name"], "rotate_left")
        self.assertEqual(first["observed_targets"][1]["authenticated_definition"]["source_sha256"], "direct-source")
        self.assertEqual(second["observed_targets"][0]["authenticated_macro_declaration"]["declaration"]["name"], "swap_bytes")

    def test_macro_call_site_requires_exact_observed_name_and_range(self):
        for field, replacement in (("text", "different"), ("range", span(99))):
            with self.subTest(field=field):
                report = hierarchy()
                report["nodes"][0]["outgoing"]["calls"][1]["from_range_excerpts"][0][field] = replacement
                with self.assertRaisesRegex(ValueError, "macro call site differs"):
                    authenticate_macro_call_sites(report)
