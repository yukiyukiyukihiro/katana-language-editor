# Documentation-only validation

Only regular Markdown files in the allowlist in `scripts/docs_gate.py` are eligible for lightweight documentation validation. The documentation workflow is separate and does not skip the required CI or release-preflight jobs. A release branch always requires full validation.

The commit hook validates the staged Git tree. Pushes still run the release branch's existing issue, dependency, and isolated Linux checks. The documentation workflow reads the classifier from the base commit so the change under review cannot replace its classification policy.

Use Node.js 22 or later and install the same Markdown linter as the documentation workflow:

```sh
npm install -g markdownlint-cli@0.50.1
```

The linter checks broken reference labels, duplicate references, empty links and final newlines, plus repository-local link targets and Markdown fence structure. External URLs are validated for syntax; network availability is not a deterministic CI requirement. These checks read staged or committed content, not an unstaged working copy.

Run the regression suite:

```sh
python3 -m unittest discover -s scripts -p test_docs_gate.py
```
