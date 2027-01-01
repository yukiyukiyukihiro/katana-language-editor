use super::super::{NATIVE, PREFLIGHT, STORYBOOK};
use super::{mutate, validate};
use crate::release_gate_sources::{JUSTFILE, RELEASE_WORKFLOW, TEST_AND_BUILD_WORKFLOW};

fn rejected(native: &str) {
    assert!(
        validate(
            native,
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            RELEASE_WORKFLOW,
            STORYBOOK,
            JUSTFILE
        )
        .is_err()
    );
}

#[test]
fn d2_provenance_rejects_missing_skipped_or_noncanonical_record_step() -> Result<(), String> {
    reject_noncanonical_provenance_changes()?;
    reject_native_input_and_version_changes()?;
    Ok(())
}

fn reject_noncanonical_provenance_changes() -> Result<(), String> {
    reject_checkout_provenance_changes()?;
    reject_checkout_identity_changes()
}

fn reject_checkout_provenance_changes() -> Result<(), String> {
    for (before, after) in [
        (
            "      - name: checkout-provenance\n",
            "      - name: other-provenance\n",
        ),
        ("        id: checkout-provenance\n", ""),
        (
            "        id: checkout-provenance\n",
            "        id: checkout-provenance\n        if: false\n",
        ),
        (
            "        run: python3 scripts/testing/d2_checkout_provenance.py\n",
            "        run: python3 scripts/testing/d2_checkout_provenance.py --fixture\n",
        ),
        (
            "        run: python3 scripts/testing/d2_checkout_provenance.py\n",
            "        run: echo KLE_D2_CHECKOUT_PROVENANCE_V1={}\n",
        ),
    ] {
        rejected(&mutate(NATIVE, before, after)?);
    }
    Ok(())
}

fn reject_checkout_identity_changes() -> Result<(), String> {
    for (before, after) in [
        ("      - name: Checkout KLE\n", "      - name: Checkout\n"),
        (
            "ref: ${{ github.sha }}",
            "ref: ${{ github.event.pull_request.head.sha }}",
        ),
        (
            "        id: checkout-provenance\n",
            "        id: checkout-provenance\n        env:\n          KLE_D2_NATIVE_ISOLATED: '1'\n",
        ),
    ] {
        rejected(&mutate(NATIVE, before, after)?);
    }
    Ok(())
}

fn reject_native_input_and_version_changes() -> Result<(), String> {
    for (before, after) in [
        (
            "        id: native-verification\n",
            "        id: native-verification\n        env:\n          KLE_D2_NATIVE_ISOLATED: '1'\n",
        ),
        (" --in-job\n", "\n"),
        (
            "          python-version: '3.11'\n",
            "          python-version: '3.10'\n",
        ),
        (
            "uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0",
            "uses: actions/setup-python@v6",
        ),
        (
            "      - name: Install Python\n",
            "      - name: Removed Python\n",
        ),
    ] {
        rejected(&mutate(NATIVE, before, after)?);
    }
    Ok(())
}

#[test]
fn d2_provenance_rejects_record_after_cargo_or_before_python_setup() -> Result<(), String> {
    let record = "      - name: checkout-provenance\n        id: checkout-provenance\n        run: python3 scripts/testing/d2_checkout_provenance.py\n\n";
    let without = mutate(NATIVE, record, "")?;
    let late = mutate(
        &without,
        "      - name: native-execution\n",
        &format!("{record}      - name: native-execution\n"),
    )?;
    rejected(&late);
    let early = mutate(
        &without,
        "      - name: Install Python\n",
        &format!("{record}      - name: Install Python\n"),
    )?;
    rejected(&early);
    Ok(())
}
