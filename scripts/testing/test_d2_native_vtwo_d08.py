"""D08 closed-ID regression through real parser, replay, producer and consumer."""

import unittest

from d2_native.d08_replay_boundary_cases import BoundaryCases
from d2_native.d08_replay_parser_cases import ParserCases
from d2_native.d08_replay_raw import SYSTEMS


class D08ReplayTests(unittest.TestCase):
    def test_independent_literal_table(self):
        ParserCases(self).literal_table()

    def test_linux_list_and_pass(self):
        ParserCases(self).positive("Linux")

    def test_darwin_list_and_pass(self):
        ParserCases(self).positive("Darwin")

    def test_windows_list_and_pass(self):
        ParserCases(self).positive("Windows")

    def test_each_required_id_missing_from_list(self):
        ParserCases(self).missing(listing=True)

    def test_each_required_id_missing_from_pass(self):
        ParserCases(self).missing(listing=False)

    def test_wrong_os_ids(self):
        ParserCases(self).wrong_os()

    def test_wrong_binary(self):
        ParserCases(self).wrong_binary()

    def test_unknown_os(self):
        ParserCases(self).unknown_os()

    def test_unknown_id(self):
        ParserCases(self).unknown_id()

    def test_duplicate_list_id(self):
        ParserCases(self).malformed("duplicate-list")

    def test_duplicate_pass_id(self):
        ParserCases(self).malformed("duplicate-pass")

    def test_non_ok_pass(self):
        ParserCases(self).malformed("non-ok")

    def test_filtered_required_id(self):
        ParserCases(self).filtered()

    def test_list_footer_count(self):
        ParserCases(self).malformed("list-count")

    def test_result_count(self):
        ParserCases(self).malformed("result-count")

    def test_nonzero_process_exit(self):
        ParserCases(self).nonzero()

    def test_producer_consumer_base_tests_all_os(self):
        for system in SYSTEMS:
            BoundaryCases(self).positive(system, "base-tests")

    def test_producer_consumer_coverage_all_os(self):
        for system in SYSTEMS:
            BoundaryCases(self).positive(system, "coverage")

    def test_producer_consumer_native_and_component_base(self):
        BoundaryCases(self).positive("Darwin", "native")

    def test_producer_rejects_missing_evidence(self):
        BoundaryCases(self).missing_producer()

    def test_consumer_rejects_missing_with_rehashed_records(self):
        BoundaryCases(self).missing_consumer()

    def test_consumer_rejects_source_table_drift(self):
        BoundaryCases(self).source_drift()

    def test_consumer_rejects_missing_process_proof(self):
        BoundaryCases(self).missing_process()

    def test_closed_unit_ids_and_policy(self):
        BoundaryCases(self).unit_domain()
