use crate::source_closure::operational_lifecycle::run_cli;

const SELECT: &str = "select-host-effect-stage";
const CASE: &str = "--case";
const TRANSFER: &str = "tab-drag-same-position-group-transfer";
const UNGROUP: &str = "tab-drag-same-position-ungroup";
const POSITION: &str = "tab-drag-different-position-ungroup";
const UNKNOWN: &str = "tab-drag-same-position";
const PLAN: &str = "--plan";
const UPLOADED_PLAN: &str = "uploaded.json";

#[test]
fn selector_dispatches_both_cases_to_plan_validation() {
    const PROFILE: &str = "--profile-id";
    const INVALID_PROFILE: &str = "not-a-captured-profile";
    const EXPECTED: &str = "unsupported host effect plan profile: not-a-captured-profile";
    for case in [TRANSFER, UNGROUP, POSITION] {
        /* WHY: 不正なプロファイルで打ち切り、正規プランの読み込み前の配線を検査する。 */
        let args = [SELECT, CASE, case, PROFILE, INVALID_PROFILE].map(str::to_owned);
        assert_eq!(run_cli(&args), Err(EXPECTED.into()));
    }
}

#[test]
fn selector_rejects_open_or_ambiguous_inputs_before_plan_validation() {
    const MISSING: &str = "missing required option --case";
    const DUPLICATE: &str = "option --case must occur exactly once";
    const UNKNOWN_CASE: &str = "unknown host effect stage case: tab-drag-same-position";
    const UNKNOWN_OPTION: &str = "unknown source-closure option: --plan";
    for (args, error) in [
        (&[SELECT][..], MISSING),
        (&[SELECT, CASE, TRANSFER, CASE, UNGROUP], DUPLICATE),
        (&[SELECT, CASE, UNKNOWN], UNKNOWN_CASE),
        (
            &[SELECT, CASE, TRANSFER, PLAN, UPLOADED_PLAN],
            UNKNOWN_OPTION,
        ),
    ] {
        let args = args.iter().copied().map(str::to_owned).collect::<Vec<_>>();
        assert_eq!(run_cli(&args), Err(error.into()));
    }
}
