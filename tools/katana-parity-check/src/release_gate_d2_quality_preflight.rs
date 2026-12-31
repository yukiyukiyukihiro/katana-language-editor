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

      - name: Checkout katana-ui-core
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with:
          repository: yukiyukiyukihiro/katana-ui-core
          ref: v0.11.0
          path: katana-ui-core

      - name: Install release toolchain
        uses: ./katana-language-editor/.github/actions/release-toolchain
        with:
          cache-key: release-preflight-ubuntu-stable-all-features

      - name: Resolve version
        id: version
        if: github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/v')
        shell: bash
        env:
          RELEASE_HEAD_REF: ${{ github.head_ref }}
        run: bash scripts/release/resolve-release-version.sh "$GITHUB_EVENT_NAME" "" "$RELEASE_HEAD_REF"

      # リリース時は release-preflight-check の依存で同じ全件検査を実行する。
      - name: Quality gate
        if: github.event_name == 'pull_request' && !startsWith(github.head_ref, 'release/v')
        run: xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24 -nolisten tcp" just pre-push-check

      - name: Release preflight
        if: github.event_name == 'workflow_dispatch' || startsWith(github.head_ref, 'release/v')
        run: xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24 -nolisten tcp" just VERSION="${{ steps.version.outputs.version }}" release-preflight-check"#;
