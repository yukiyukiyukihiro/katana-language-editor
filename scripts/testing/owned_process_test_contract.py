"""Real unsupported-host assertions and diagnostic collection for owned tests."""


def require_live(test, process):
    if process.poll() is not None:
        stdout, stderr = process.communicate(timeout=20)
        test.fail(f"owned test child exited before readiness/signal ({process.returncode}):\n"
                  + stdout + stderr)


def assert_unsupported(test, process, ipc_module, ipc, phase, pending=0):
    stdout, stderr = process.communicate(timeout=20)
    test.assertEqual(process.returncode, 125, stdout + stderr)
    record = ipc_module.read(ipc / phase / "result.json")
    error = ("unsupported POSIX ownership backend: darwin; "
             "descendant ownership cannot be authenticated")
    test.assertEqual(record["errors"], [error], stderr)
    test.assertIn(error, stderr)
    test.assertIs(record["cleanup_complete"], False)
    test.assertEqual(record["registration"], "pending")
    test.assertIsNone(record["returncode"])
    if pending is not None:
        test.assertEqual(record["pending_signal"], pending)
    for field in ("identity", "command_pid", "direct_child_waited", "direct_child_result"):
        test.assertNotIn(field, record)
    test.assertFalse((ipc / phase / "identity.json").exists())
    with test.assertRaises(ValueError):
        ipc_module.check(ipc, phase)
    test.assertTrue(ipc.exists())
    observations = getattr(test, "owned_observations", [])
    observations.append(dict(kind="real-unsupported-host-contract", record=record,
                             stdout=stdout, stderr=stderr, pipes_closed=(
                                 process.stdout.closed and process.stderr.closed)))
    test.owned_observations = observations
    return record
