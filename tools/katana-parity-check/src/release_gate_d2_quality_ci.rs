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
        uses: actions/checkout@de0fac2e4500dabe0009e67214ff5f5447ce83dd # v6.0.2
        with:
          path: katana-language-editor
          ref: ${{ github.sha }}

      - name: Checkout fixed KatanA reference
        uses: actions/checkout@de0fac2e4500dabe0009e67214ff5f5447ce83dd # v6.0.2
        with:
          repository: HiroyukiFuruno/KatanA
          ref: 4f6a6287c650a38633c7baeb544a92e739c68567
          path: katana

      - name: Install Linux native dependencies
        if: matrix.os == 'ubuntu-latest'
        run: |
          bash .github/scripts/install-linux-editor-dependencies.sh
          sudo apt-get install --yes ffmpeg xvfb xauth

      - name: Install macOS motion artifact encoder
        if: matrix.os == 'macos-latest'
        run: brew install ffmpeg

      - name: Install Windows motion artifact encoder
        if: matrix.os == 'windows-latest'
        run: choco install ffmpeg --yes --no-progress

      - name: Install Python for the test runner
        uses: actions/setup-python@ece7cb06caefa5fff74198d8649806c4678c61a1 # v6
        with:
          python-version: '3.14.3'

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@3c5f7ea28cd621ae0bf5283f0e981fb97b8a7af9 # master
        with:
          toolchain: stable
          components: clippy, rustfmt, llvm-tools-preview

      - name: Cache Rust build outputs
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: ci-${{ matrix.os }}-stable-default

      - name: Install cargo-llvm-cov
        if: matrix.os == 'ubuntu-latest'
        uses: taiki-e/install-action@cargo-llvm-cov

      - name: Install just
        uses: taiki-e/install-action@just

      - name: Install Lefthook for real hook integration tests
        run: npm install --global lefthook@2.2.0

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
        uses: actions/upload-artifact@v4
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
