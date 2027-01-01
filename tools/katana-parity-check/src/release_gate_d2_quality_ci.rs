/* WHY: producerの依存辺・OS集合・実検査を同時に固定し、aggregateだけの成功を拒否する。 */
pub(super) const CI_QUALITY: &str = r#"  quality:
    name: Quality
    strategy:
      matrix:
        os: [macos-latest, ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    defaults:
      run:
        working-directory: katana-language-editor
    steps:
      - name: Disable Git line-ending conversion
        run: git config --global core.autocrlf false
        working-directory: ${{ github.workspace }}

      - name: Checkout KLE
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          path: katana-language-editor
          ref: ${{ github.sha }}

      - name: Checkout fixed KatanA reference
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          repository: HiroyukiFuruno/KatanA
          ref: 4f6a6287c650a38633c7baeb544a92e739c68567
          path: katana

      - name: Install native media dependencies
        shell: bash
        run: bash .github/scripts/install-ci-media.sh

      - name: Install Python for the test runner
        uses: actions/setup-python@6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 # v7.1.0
        with:
          python-version: '3.14.3'

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@d915a31d3cb64096b97269d1c7dd6373c82e7d31 # master
        with:
          toolchain: stable
          components: clippy, rustfmt, llvm-tools-preview

      - name: Cache Rust build outputs
        uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3
        with:
          shared-key: ci-${{ matrix.os }}-stable-default

      - name: Install cargo-llvm-cov
        if: matrix.os == 'ubuntu-latest'
        uses: taiki-e/install-action@fe39cc19c8f6b1bc171c48a13a5da942d7cdecbd # v2.91.13
        with:
          tool: cargo-llvm-cov

      - name: Install just
        uses: taiki-e/install-action@fe39cc19c8f6b1bc171c48a13a5da942d7cdecbd # v2.91.13
        with:
          tool: just

      - name: Install Lefthook for real hook integration tests
        run: npm install --global lefthook@2.3.3

      - name: Check types
        run: just check-types

      - name: Check formatting
        if: matrix.os != 'windows-latest'
        run: just fmt-check

      - name: Run Windows format check
        if: matrix.os == 'windows-latest'
        run: cargo fmt --all -- --check

      - name: Run linter
        if: matrix.os != 'windows-latest'
        run: just lint

      - name: Run AST linter
        if: matrix.os != 'windows-latest'
        run: just ast-lint

      - name: Produce and verify tab group media evidence
        shell: bash
        env:
          KLE_TAB_GROUP_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-collapse
          KLE_TAB_GROUP_EXPANSION_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-expansion
          KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-clear-active
          KLE_TAB_GROUP_OUTSIDE_ACTIVE_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-outside-active
          KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-transfer
          KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR: ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-ungroup
        run: |
          set -euo pipefail
          if test "$RUNNER_OS" = Linux; then
            xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24" just tab-group-media-evidence
          else
            just tab-group-media-evidence
          fi

      - name: Upload verified tab group media evidence
        if: success()
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: kle-tab-group-media-evidence-${{ matrix.os }}
          if-no-files-found: error
          path: |
            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-collapse
            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-expansion
            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-clear-active
            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-outside-active
            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-transfer
            ${{ runner.temp }}/kle-tab-group-media-${{ github.run_id }}-${{ github.run_attempt }}-ungroup

      - name: Run tests
        if: matrix.os != 'ubuntu-latest'
        run: just unit-test

      - name: Run Linux tests
        if: matrix.os == 'ubuntu-latest'
        run: xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24" just unit-test

      - name: Compare Markdown semantics with fixed KatanA
        run: just katana-authoring-oracle-check

      - name: Run Issue and cleanup policy tests
        run: just governance-test

      - name: Run coverage
        if: matrix.os == 'ubuntu-latest'
        run: xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24" just coverage"#;
