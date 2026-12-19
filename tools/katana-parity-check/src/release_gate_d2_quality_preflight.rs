/* WHY: preflightの必須検査とrelease限定条件の両方を維持する。 */
pub(super) const PREFLIGHT_QUALITY: &str = r#"  quality:
    runs-on: ubuntu-latest
    defaults:
      run:
        working-directory: katana-language-editor
    steps:
      - name: Disable Git line-ending conversion
        run: git config --global core.autocrlf false
        working-directory: ${{ github.workspace }}

      - name: Checkout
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

      - name: Checkout katana-ui-core
        uses: actions/checkout@de0fac2e4500dabe0009e67214ff5f5447ce83dd # v6.0.2
        with:
          repository: HiroyukiFuruno/katana-ui-core
          ref: v0.8.4
          path: katana-ui-core

      - name: Install Linux native dependencies
        run: |
          bash .github/scripts/install-linux-editor-dependencies.sh
          sudo apt-get install --yes ffmpeg xvfb xauth

      - name: Install Rust
        uses: dtolnay/rust-toolchain@3c5f7ea28cd621ae0bf5283f0e981fb97b8a7af9 # master
        with:
          toolchain: stable
          components: clippy, rustfmt

      - name: Cache cargo
        uses: Swatinem/rust-cache@v2
        with:
          shared-key: release-preflight-ubuntu-stable-all-features

      - name: Install just
        uses: taiki-e/install-action@just

      - name: Install Lefthook for governance validation
        run: npm install --global lefthook@2.2.0

      - name: Install cargo-llvm-cov
        uses: taiki-e/install-action@cargo-llvm-cov

      - name: Resolve version
        id: version
        if: github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/v')
        shell: bash
        env:
          RELEASE_HEAD_REF: ${{ github.head_ref }}
        run: bash scripts/release/resolve-release-version.sh "$GITHUB_EVENT_NAME" "" "$RELEASE_HEAD_REF"

      - name: Quality gate
        run: xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24 -nolisten tcp" just pre-push-check

      - name: Release preflight
        if: github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/v')
        run: xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24 -nolisten tcp" just VERSION="${{ steps.version.outputs.version }}" release-preflight-check"#;
