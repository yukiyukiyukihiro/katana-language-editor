"""Authenticate a completed hosted Storybook diagnostic; no release/native input claim."""

import argparse
import json
import tempfile
from pathlib import Path

import host_effect_github
import host_effect_join
import kle_host_workflow_inputs as inputs
from d2_native.contract import decimal, require
from d2_native.shapes import sha
from kle_host_workflow_reviewed import download_reviewed


def join(run_id, attempt, candidate, *, require_collapse_document=False, require_tab_ungroup=False,
         require_tab_transfer=False, require_tab_position_reorder=False):
    archives = collect_diagnostic_archives(
        run_id, attempt, candidate, require_collapse_document=require_collapse_document,
        require_tab_ungroup=require_tab_ungroup,
        require_tab_transfer=require_tab_transfer,
        require_tab_position_reorder=require_tab_position_reorder,
    )
    return host_effect_join.diagnostic_summary(archives)


def collect_diagnostic_archives(run_id, attempt, candidate, *,
                                require_collapse_document=False, require_tab_ungroup=False,
                                require_tab_transfer=False, require_tab_position_reorder=False):
    """Keep the canonical selection and authenticated originals in one operation."""
    require(sum((require_collapse_document, require_tab_ungroup, require_tab_transfer,
                 require_tab_position_reorder)) <= 1,
            "choose one hosted diagnostic archive format")
    sha(candidate)
    require(inputs.git("rev-parse", "HEAD").decode("ascii").strip() == candidate,
            "local KLE checkout must match the dispatched candidate")
    require(not inputs.git("status", "--porcelain=v1", "--untracked-files=normal"),
            "post-run join requires a clean candidate checkout")
    mapping = inputs.checked_in_mapping()
    reviewed = download_reviewed(run_id, attempt, candidate)
    inputs.validate_reviewed_files(reviewed, mapping)
    with tempfile.TemporaryDirectory(prefix="kle-host-reviewed-") as directory:
        root = Path(directory)
        for name in inputs.INPUTS.values():
            (root / name).write_bytes(reviewed[name])
        source_args = inputs.input_args(root)
        options = {}
        if require_tab_ungroup:
            options["case"] = inputs.UNGROUP_CASE
        elif require_tab_transfer:
            options["case"] = inputs.TRANSFER_CASE
        elif require_tab_position_reorder:
            options["case"] = inputs.POSITION_CASE
        selections = [inputs.select(source_args, profile, run_id, **options)
                      for profile in host_effect_join.PROFILES.values()]
        identity = inputs.require_agreement(selections)
        # WHY: アップロードされたplanではなく固定ソースから取得した対象で照合する。
        if require_tab_ungroup:
            return host_effect_join.collect_diagnostic_archives(
                run_id, attempt, candidate, source_args, archive_format=host_effect_github.UNGROUP_FORMAT,
                **identity,
            )
        if require_tab_transfer:
            return host_effect_join.collect_diagnostic_archives(
                run_id, attempt, candidate, source_args, archive_format=host_effect_github.TRANSFER_FORMAT,
                **identity,
            )
        if require_tab_position_reorder:
            return host_effect_join.collect_diagnostic_archives(
                run_id, attempt, candidate, source_args,
                archive_format=host_effect_github.POSITION_FORMAT, **identity,
            )
        collect = (host_effect_join.collect_collapse_document_archives if require_collapse_document
                   else host_effect_join.collect_diagnostic_archives)
        return collect(
            run_id, attempt, candidate, source_args, **identity,
        )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-id", required=True, type=decimal)
    parser.add_argument("--attempt", required=True, type=decimal)
    parser.add_argument("--candidate", required=True)
    formats = parser.add_mutually_exclusive_group()
    formats.add_argument("--require-collapse-document", action="store_true",
                        help="require same-archive collapse document originals on all profiles")
    formats.add_argument("--require-tab-ungroup", action="store_true",
                         help="require same-slot tab ungroup archives on all profiles")
    formats.add_argument("--require-tab-transfer", action="store_true",
                         help="require cross-group tab transfer archives on all profiles")
    formats.add_argument("--require-tab-position-reorder", action="store_true",
                         help="require different-position tab reorder archives on all profiles")
    args = parser.parse_args()
    profiles = join(args.run_id, args.attempt, args.candidate,
                    require_collapse_document=args.require_collapse_document,
                    require_tab_ungroup=args.require_tab_ungroup,
                    require_tab_transfer=args.require_tab_transfer,
                    require_tab_position_reorder=args.require_tab_position_reorder)
    scope = "synthetic Storybook component diagnostic"
    if args.require_collapse_document:
        scope = "synthetic Storybook collapse document diagnostic"
    elif args.require_tab_ungroup:
        scope = "synthetic Storybook same-slot tab ungroup diagnostic"
    elif args.require_tab_transfer:
        scope = "synthetic Storybook cross-group tab transfer diagnostic"
    elif args.require_tab_position_reorder:
        scope = "synthetic Storybook different-position tab reorder diagnostic"
    print(json.dumps({"scope": scope, "profiles": profiles},
                     sort_keys=True))


if __name__ == "__main__":
    main()
