/* WHY: 公開前の必須経路を固定し、条件追加やskipによる成功扱いを拒否する。 */
pub(super) const NATIVE_WORKFLOW: &str = r#"name: D2 native acceptance

on:
  workflow_call:

permissions:
  contents: read
  actions: read

jobs:
  native-copy:
    name: D2 Native Copy
    runs-on: macos-latest
    defaults:
      run:
        shell: bash
        working-directory: katana-language-editor
    steps:
      - name: Checkout KLE
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          path: katana-language-editor
          ref: ${{ github.sha }}

      - name: Install Python
        uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0
        with:
          python-version: '3.11'

      - name: checkout-provenance
        id: checkout-provenance
        run: python3 scripts/testing/d2_checkout_provenance.py

      - name: Install Rust
        uses: dtolnay/rust-toolchain@d915a31d3cb64096b97269d1c7dd6373c82e7d31 # master
        with:
          toolchain: stable

      - name: Compile all features and targets
        run: cargo test --workspace --all-targets --all-features --locked --no-run

      - name: native-execution
        id: native-execution
        env:
          KLE_D2_NATIVE_ISOLATED: '1'
          KLE_D2_NATIVE_RUNNER_OS: macOS
          KLE_D2_NATIVE_RUNNER_ENVIRONMENT: github-hosted
          KLE_D2_NATIVE_STEP: native-copy
          KLE_D2_NATIVE_EXPECTED_SHA: ${{ github.sha }}
        run: |
          set -euo pipefail
          test "$(git rev-parse HEAD)" = "$KLE_D2_NATIVE_EXPECTED_SHA"
          python3 scripts/testing/d2_native_acceptance.py native --jobs 1 --receipt "${{ runner.temp }}/kle-d2-native-evidence/receipt.json"

      - name: native-verification
        id: native-verification
        run: |
          set -euo pipefail
          python3 scripts/testing/d2_native_acceptance.py verify-receipt --receipt "${{ runner.temp }}/kle-d2-native-evidence/receipt.json" --run-id "$GITHUB_RUN_ID" --run-attempt "$GITHUB_RUN_ATTEMPT" --expected-sha "$(git rev-parse HEAD)" --in-job

      - name: Upload verified native evidence
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: kle-d2-native-${{ github.run_id }}-${{ github.run_attempt }}
          path: |
            ${{ runner.temp }}/kle-d2-native-evidence/receipt.json
            ${{ runner.temp }}/kle-d2-native-evidence/raw/
            ${{ runner.temp }}/kle-d2-native-evidence/evidence/
          if-no-files-found: error
          retention-days: 14"#;

pub(super) const CI_NATIVE_CALL: &str = r#"  d2-native:
    uses: ./.github/workflows/d2-native-acceptance.yml
    permissions:
      contents: read
      actions: read"#;

pub(super) const CI_RESULT_GATE: &str = r#"  test:
    name: Test and Build
    needs: [quality, d2-native]
    if: ${{ always() }}
    strategy:
      matrix:
        os: [macos-latest, ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - name: Require every quality and native result
        shell: bash
        env:
          QUALITY_RESULT: ${{ needs.quality.result }}
          NATIVE_RESULT: ${{ needs.d2-native.result }}
        run: |
          set -euo pipefail
          test "$QUALITY_RESULT" = success
          test "$NATIVE_RESULT" = success"#;

pub(super) const PREFLIGHT_RESULT_GATE: &str = r#"  preflight:
    needs: [quality, d2-native]
    if: ${{ always() }}
    runs-on: ubuntu-latest
    steps:
      - name: Require every quality and native result
        shell: bash
        env:
          QUALITY_RESULT: ${{ needs.quality.result }}
          NATIVE_RESULT: ${{ needs.d2-native.result }}
        run: |
          set -euo pipefail
          test "$QUALITY_RESULT" = success
          test "$NATIVE_RESULT" = success"#;

pub(super) const RELEASE_NATIVE_CALL: &str = r#"  d2-native:
    if: >
      (github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected) || (
        github.event.pull_request.merged == true &&
        github.event.pull_request.head.repo.full_name == github.repository &&
        startsWith(github.event.pull_request.head.ref, 'release/v')
      )
    uses: ./.github/workflows/d2-native-acceptance.yml
    permissions:
      contents: read
      actions: read"#;

pub(super) const RELEASE_SOURCE_CLOSURE_CALL: &str = r#"  source-closure:
    if: >
      (github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected) || (
        github.event.pull_request.merged == true &&
        github.event.pull_request.head.repo.full_name == github.repository &&
        startsWith(github.event.pull_request.head.ref, 'release/v')
      )
    uses: ./.github/workflows/source-closure.yml
    permissions:
      contents: read"#;

pub(super) const RELEASE_IME_CALL: &str = r#"  native-ime:
    if: >
      (github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected && inputs.publish_crates == true) || (
        github.event.pull_request.merged == true &&
        github.event.pull_request.head.repo.full_name == github.repository &&
        startsWith(github.event.pull_request.head.ref, 'release/v')
      )
    uses: ./.github/workflows/native-ime-acceptance.yml
    permissions:
      contents: read"#;

pub(super) const RELEASE_PREAMBLE: &str = r#"  release:
    needs: [source-closure, d2-native, native-ime]
    if: >
      always() && (
        (github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected) || (
          github.event.pull_request.merged == true &&
          github.event.pull_request.head.repo.full_name == github.repository &&
          startsWith(github.event.pull_request.head.ref, 'release/v')
        )
      )
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: katana-language-editor
    steps:"#;

pub(super) const RELEASE_RESULTS: &str = r#"      - name: Require source closure and native success
        working-directory: ${{ github.workspace }}
        env:
          SOURCE_RESULT: ${{ needs.source-closure.result }}
          NATIVE_RESULT: ${{ needs.d2-native.result }}
          IME_RESULT: ${{ needs.native-ime.result }}
        run: |
          set -euo pipefail
          test "$SOURCE_RESULT" = success
          test "$NATIVE_RESULT" = success
          test "$IME_RESULT" = success"#;

pub(super) const RELEASE_DOWNLOAD: &str = r#"      - name: Download D2 native evidence
        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2
        with:
          name: kle-d2-native-${{ github.run_id }}-${{ github.run_attempt }}
          path: ${{ runner.temp }}/kle-d2-native-artifact"#;

pub(super) const RELEASE_PROOF: &str = r#"      - name: Verify D2 native publication proof
        env:
          GH_TOKEN: ${{ github.token }}
          D2_NATIVE_RECEIPT: ${{ runner.temp }}/kle-d2-native-artifact/receipt.json
        run: python3 scripts/testing/d2_native_acceptance.py verify-receipt --receipt "$D2_NATIVE_RECEIPT" --run-id "$GITHUB_RUN_ID" --run-attempt "$GITHUB_RUN_ATTEMPT" --expected-sha "$(git rev-parse HEAD)""#;
