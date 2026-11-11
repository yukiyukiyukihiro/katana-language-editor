"""Exact callsite/context/typed-parameter matching without runtime guesses."""

from collections import defaultdict

from .common import packed
from .event_obligation_cases import expected_cases
from .event_records import Violation


def subtests_by_source(events):
    groups = defaultdict(list)
    for event in events:
        if event["kind"] == "subtest":
            groups[event["source_id"]].append(event)
    return groups


def observed_cases(source, events, declared):
    groups, violations = defaultdict(list), []
    for event in events:
        if event["kind"] != "subtest" or event["source_id"] != source:
            continue
        key = (event["callsite"], event["context_hash"])
        if key not in declared:
            code = ("subtest_context_mismatch" if any(site == key[0] for site, _ in declared)
                    else "unknown_subtest_callsite")
            violations.append(Violation(code, (event["seq"],), (source,)))
        groups[key].append(event)
    return groups, violations


def match_cases(source, obligation, observed):
    violations, seen = [], defaultdict(list)
    expected = expected_cases(obligation)
    if expected is None:
        violations.append(Violation("obligation_binding_pending", (), (source,)))
    for event in observed:
        encoded = packed(event["params"])
        seen[encoded].append(event["seq"])
        if expected is not None and encoded not in expected:
            violations.append(Violation("unexpected_subtest_case", (event["seq"],), (source,)))
    for sequences in seen.values():
        if len(sequences) > 1:
            violations.append(Violation("duplicate_subtest_case", tuple(sequences), (source,)))
    if expected is not None and expected - set(seen):
        violations.append(Violation("missing_subtest_case", (), (source,)))
    return violations


def obligation_violations(inventory, policy, plan, events):
    violations = []
    rows = {row["source_id"]: row for row in inventory["rows"]}
    observations = subtests_by_source(events)
    for source, _ in plan["required_pairs"]:
        obligations = policy["sources"][source]["subtest_obligations"]
        declared = {(item["callsite"], item["context_hash"]) for item in obligations}
        groups, errors = observed_cases(source, observations[source], declared)
        violations.extend(errors)
        inventory_sites = {(item["callsite"], item["context_hash"])
                           for item in rows[source]["subtest_obligations"]}
        for obligation in obligations:
            key = (obligation["callsite"], obligation["context_hash"])
            if key not in inventory_sites:
                violations.append(Violation("subtest_inventory_mismatch", (), (source,)))
            violations.extend(match_cases(source, obligation, groups[key]))
    return violations
