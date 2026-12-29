#!/usr/bin/env bash
set -euo pipefail

case "$RUNNER_OS" in
  Linux)
    bash .github/scripts/install-linux-editor-dependencies.sh
    sudo apt-get install --yes ffmpeg xvfb xauth
    ;;
  macOS) brew install ffmpeg ;;
  Windows) choco install ffmpeg --yes --no-progress ;;
  *) echo "Unsupported runner: $RUNNER_OS" >&2; exit 1 ;;
esac
