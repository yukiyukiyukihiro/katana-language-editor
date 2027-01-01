"""Structural contracts for native IME capture and release wiring."""

import os
import re
import subprocess
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CAPTURE = ROOT / ".github/workflows/native-ime-acceptance.yml"
RELEASE = ROOT / ".github/workflows/release.yml"
PLATFORMS = ("macos", "windows", "linux")
CAPTURE_NAMES = ("Capture native IME", "Verify native IME evidence",
                 "Upload native IME evidence")
PUBLISH_NAMES = ("Create release tag", "Create GitHub Release", "Publish crates.io")
STATION_CONFIG_VARS = (
    "KLE_NATIVE_IME_DRIVER_SHA256_MACOS",
    "KLE_NATIVE_IME_DRIVER_SHA256_WINDOWS",
    "KLE_NATIVE_IME_DRIVER_SHA256_LINUX",
)
NATIVE_IF = """    if: >
      (github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master' && github.ref_protected && inputs.publish_crates == true) || (
        github.event.pull_request.merged == true &&
        github.event.pull_request.head.repo.full_name == github.repository &&
        startsWith(github.event.pull_request.head.ref, 'release/v')
      )"""


def steps(source):
    return re.findall(r"^      - name: .*?(?=^      - name:|\Z)", source,
                      flags=re.MULTILINE | re.DOTALL)


def named_step(source, name):
    matches = [block for block in steps(source)
               if block.startswith(f"      - name: {name}\n")]
    if len(matches) != 1:
        raise AssertionError(f"expected one step: {name}")
    return matches[0].rstrip()


def run_station_config(source, values):
    block = named_step(source, "Validate station config")
    script = block.split("        run: |\n", 1)[1]
    script = "\n".join(line[10:] for line in script.splitlines()) + "\n"
    environment = {key: value for key, value in os.environ.items()
                   if key not in (*STATION_CONFIG_VARS, "BASH_ENV", "ENV")}
    return subprocess.run(("bash", "-euo", "pipefail", "-c", script),
                          env={**environment, **values}, capture_output=True,
                          text=True, check=False, timeout=5)


def job(source, name):
    blocks = re.split(r"(?=^  [a-z][a-z0-9-]+:\s*$)", source, flags=re.MULTILINE)
    matches = [block for block in blocks if block.startswith(f"  {name}:\n")]
    if len(matches) != 1:
        raise AssertionError(f"expected one job: {name}")
    return matches[0]


def verify_capture(source):
    station = job(source, "station-config")
    if ("runs-on: ubuntu-latest\n" not in station or
            "timeout-minutes: 5\n" not in station or
            "    permissions: {}\n" not in station or
            "actions/checkout" in station or
            "github.token" in station or
            "secrets." in station):
        raise AssertionError("station-config must be bounded, checkout-free, and token-free")
    for variable in STATION_CONFIG_VARS:
        reference = f"{variable}: ${{{{ vars.{variable} }}}}"
        if station.count(reference) != 1:
            raise AssertionError(f"station-config must reference {variable} exactly once")
    capture = job(source, "capture")
    if "    needs: station-config\n" not in capture or re.search(r"^    if:", capture, re.M):
        raise AssertionError("capture must wait for station-config")
    expected_matrix = """        include:
          - platform: macos
            runner: macOS
            python: python3
            executable_suffix: ''
            driver_digest: KLE_NATIVE_IME_DRIVER_SHA256_MACOS
          - platform: windows
            runner: Windows
            python: python
            executable_suffix: .exe
            driver_digest: KLE_NATIVE_IME_DRIVER_SHA256_WINDOWS
          - platform: linux
            runner: Linux
            python: python3
            executable_suffix: ''
            driver_digest: KLE_NATIVE_IME_DRIVER_SHA256_LINUX"""
    if "    runs-on: [self-hosted, '${{ matrix.runner }}', kle-native-ime]\n" not in source:
        raise AssertionError("native IME runner labels must be exactly three")
    if expected_matrix not in source or tuple(re.findall(r"^          - platform: (\w+)$", source, re.M)) != PLATFORMS:
        raise AssertionError("native IME matrix must contain exactly macos, windows, linux")
    checkout = named_step(source, "Checkout KLE")
    if checkout != ("      - name: Checkout KLE\n"
                    "        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
                    "        with:\n"
                    "          ref: ${{ github.sha }}\n"
                    "          persist-credentials: false"):
        raise AssertionError("checkout must use the immutable SHA without credentials")
    driver = named_step(capture, "Require provisioned IME driver")
    if (capture.index(checkout) > capture.index(driver) or
            capture.index(driver) > capture.index(named_step(capture, "Build KLE Storybook")) or
            'KLE_NATIVE_IME_DRIVER_SHA256: ${{ vars[matrix.driver_digest] }}' not in driver or
            '"$PYTHON" -B scripts/testing/native_ime_capture.py --check-driver' not in driver or
            "        if:" in driver):
        raise AssertionError("the provisioned driver must match its digest before building")
    selected = [named_step(source, name) for name in CAPTURE_NAMES]
    positions = [source.index(block) for block in selected]
    if positions != sorted(positions):
        raise AssertionError("capture, verify, upload order changed")
    upload = selected[-1]
    if "name: kle-native-ime-${{ github.run_id }}-${{ github.run_attempt }}-${{ matrix.platform }}" not in upload:
        raise AssertionError("artifact name must bind run and attempt")
    if "if-no-files-found: error" not in upload or "if: always()" in source or "continue-on-error:" in source:
        raise AssertionError("native IME steps may not skip or allow failure")


def verify_station_config_bash(source):
    digest = "a" * 64
    valid = {variable: digest for variable in STATION_CONFIG_VARS}
    result = run_station_config(source, valid)
    if result.returncode != 0 or result.stdout or result.stderr:
        raise AssertionError("valid station config must pass silently")
    for variable in STATION_CONFIG_VARS:
        missing = valid.copy()
        missing.pop(variable)
        result = run_station_config(source, missing)
        platform = variable.rsplit("_", 1)[1].lower()
        if result.returncode == 0 or result.stdout.strip() != f"missing: {platform}":
            raise AssertionError(f"missing {platform} must be rejected by Bash")
    for variable in STATION_CONFIG_VARS:
        invalid = valid.copy()
        invalid[variable] = "A" * 64
        result = run_station_config(source, invalid)
        platform = variable.rsplit("_", 1)[1].lower()
        if result.returncode == 0 or result.stdout.strip() != f"invalid: {platform}":
            raise AssertionError(f"invalid {platform} must be rejected by Bash")
    result = run_station_config(source, {})
    if result.returncode != 1 or result.stdout.splitlines() != [f"missing: {p}" for p in PLATFORMS]:
        raise AssertionError("report all three missing platform configurations at once")


def verify_release(source):
    native = job(source, "native-ime")
    if NATIVE_IF not in native or "uses: ./.github/workflows/native-ime-acceptance.yml" not in native:
        raise AssertionError("native IME call must be protected and same-repository release-only")
    release = job(source, "release")
    if "needs: [source-closure, d2-native, native-ime]" not in release:
        raise AssertionError("release must require native IME")
    required = named_step(release, "Require source closure and native success")
    if 'test "$IME_RESULT" = success' not in required:
        raise AssertionError("release must require native IME success")
    verifier = named_step(release, "Verify three-OS native IME publication proof")
    publish_positions = [release.index(f"- name: {name}") for name in PUBLISH_NAMES]
    if release.index(verifier) > min(publish_positions):
        raise AssertionError("native IME verifier must precede publication")
    if "if: always()" in release or "continue-on-error:" in verifier:
        raise AssertionError("native IME success and verification cannot be bypassed")


class NativeImeCaptureWorkflowTests(unittest.TestCase):
    def test_capture_workflow_contract(self):
        verify_capture(CAPTURE.read_text(encoding="utf-8"))

    def test_release_wiring_contract(self):
        verify_release(RELEASE.read_text(encoding="utf-8"))

    def test_station_config_bash_contract(self):
        verify_station_config_bash(CAPTURE.read_text(encoding="utf-8"))

    def test_narrow_mutations_are_rejected(self):
        capture = CAPTURE.read_text(encoding="utf-8")
        release = RELEASE.read_text(encoding="utf-8")
        cases = (
            (verify_capture, capture.replace("persist-credentials: false", "persist-credentials: true", 1)),
            (verify_capture, capture.replace("${{ github.run_attempt }}", "latest", 1)),
            (verify_capture, capture.replace("if-no-files-found: error", "if-no-files-found: ignore", 1)),
            (verify_capture, capture.replace("--check-driver", "--app other", 1)),
            (verify_capture, capture.replace("needs: station-config", "needs: missing-job", 1)),
            (verify_capture, capture.replace("needs: station-config", "needs: station-config\n    if: ${{ always() }}", 1)),
            (verify_capture, capture.replace("KLE_NATIVE_IME_DRIVER_SHA256_LINUX: ${{ vars.KLE_NATIVE_IME_DRIVER_SHA256_LINUX }}", "KLE_NATIVE_IME_DRIVER_SHA256_LINUX: ${{ vars.OTHER }}", 1)),
            (verify_release, release.replace("test \"$IME_RESULT\" = success", "true", 1)),
            (verify_release, release.replace("github.ref_protected && inputs.publish_crates == true", "true", 1)),
        )
        for verifier, mutated in cases:
            with self.subTest(verifier=verifier.__name__):
                with self.assertRaises(AssertionError):
                    verifier(mutated)


if __name__ == "__main__":
    unittest.main()
