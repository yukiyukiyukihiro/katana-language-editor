"""Explicitly reviewed finite source literals, including deliberate negative probes.

These approvals cover only this tempFS experiment, never checkout bodies.
"""

import hashlib
from runner_platform import native_reporter as legacy


def sample(body="        pass\n", *, hooks="", decorator="", before=""):
    return ("import unittest\nimport sys\nfrom types import FunctionType\n" + before
            + "class Sample(unittest.TestCase):\n" + hooks + decorator
            + "    def test_one(self):\n" + body)


def inner_bridge(bundle):
    from .native_callback_closure_contract import invoke
    return invoke(bundle)


def reentry_bridge(bundle):
    from .native_callback_unit import observe_callback_unit
    return observe_callback_unit(**bundle)


CATALOG = {
    "module_callable_marker": {"test_tiny": sample(
        "        with open(__file__ + '.body-marker', 'x') as stream:\n            stream.write('ran')\n",
        before="def cleanup():\n    pass\ndef setUpModule():\n    unittest.addModuleCleanup(cleanup)\n")},
    "plain": {"test_tiny": sample()},
    "outer_inner": {"test_tiny": sample("        INNER_OUTPUT.append(inner_bridge(INNER_BUNDLE))\n")},
    "forged": {"test_tiny": sample("        self._outcome.result.addSuccess(self)\n")},
    "forged_start": {"test_tiny": sample("        self._outcome.result.startTest(self)\n")},
    "forged_skip": {"test_tiny": sample("        unittest.case._addSkip(self._outcome.result, self, 'forged')\n")},
    "clone_skip": {"test_tiny": sample("        clone = FunctionType(unittest.case._addSkip.__code__.replace(), unittest.case._addSkip.__globals__)\n        clone(self._outcome.result, self, 'clone')\n")},
    "unknown_helper": {"test_tiny": sample("        forged_helper(self._outcome.result, self)\n",
        before="def forged_helper(result, case):\n    unittest.case._addSkip(result, case, 'helper')\n")},
    "class_skip": {"test_tiny": sample("        raise AssertionError('must not run')\n")},
    "method_skip": {"test_tiny": sample("        raise AssertionError('must not run')\n", decorator="    @unittest.skip('method')\n")},
    "setup_skip": {"test_tiny": sample(hooks="    def setUp(self):\n        raise unittest.SkipTest('setup')\n")},
    "body_skip": {"test_tiny": sample("        raise unittest.SkipTest('body')\n")},
    "teardown_skip": {"test_tiny": sample(hooks="    def tearDown(self):\n        raise unittest.SkipTest('teardown')\n")},
    "cleanup_skip": {"test_tiny": sample("        self.addCleanup(self.boom)\n", hooks="    def boom(self):\n        raise unittest.SkipTest('cleanup')\n")},
    "failure": {"test_tiny": sample("        self.fail('failure')\n")},
    "error": {"test_tiny": sample("        raise RuntimeError('error')\n")},
    "expected": {"test_tiny": sample("        self.fail('expected')\n", decorator="    @unittest.expectedFailure\n")},
    "unexpected": {"test_tiny": sample(decorator="    @unittest.expectedFailure\n")},
    "profile": {"test_tiny": sample("        sys.setprofile(profile_hook)\n", before="def profile_hook(frame, event, arg):\n    pass\n")},
    "inner_remove_profile": {"test_tiny": sample("        sys.setprofile(None)\n")},
    "inner_restore_refusal": {"test_tiny": sample("        STATE['armed'] = True\n")},
    "thread": {"test_tiny": sample("        worker = threading.Thread(target=self.notify)\n        worker.start()\n        worker.join()\n",
        before="import threading\n", hooks="    def notify(self):\n        self._outcome.result.addSuccess(self)\n")},
    "super_exception": {"test_tiny": sample("        self._outcome.result.errors = Sink()\n        raise RuntimeError('body')\n",
        before="class Sink:\n    def append(self, value):\n        raise RuntimeError('real super append refused')\n    def __len__(self):\n        return 0\n")},
    "subtest": {"test_tiny": sample("        with self.subTest(x=1):\n            pass\n")},
    "unused_subtest_alias": {"test_tiny": sample("        helper = self.subTest\n        helper(x=1)\n")},
    "unexpected_subtest": {"test_tiny": sample("        result = self._outcome.result\n        result.addSubTest(self, self, None)\n")},
    "retention": {"test_tiny": sample("        self.addCleanup(self.boom)\n        self.addCleanup(self.boom)\n        self.fail('body')\n",
        hooks="    def boom(self):\n        raise RuntimeError('same')\n")},
    "buffer_replace": {"test_tiny": sample("        self._outcome.result.__dict__[CHANNEL] = []\n")},
    "reentry": {"test_tiny": sample("        REENTRY_OUTPUT.append(reentry_bridge(REENTRY_BUNDLE))\n")},
    "placeholder": {"test_tiny": sample() + "class Remaining(unittest.TestCase):\n    def test_unobserved(self):\n        with self.subTest(x=1):\n            pass\n"},
    "input_change": {"test_tiny": sample("        MUTABLE_POLICY['sources'].clear()\n")},
    "stop": {"test_tiny": sample("        self._outcome.result.stop()\n") + "class ZRemaining(unittest.TestCase):\n    def test_two(self):\n        pass\n"},
}


def holder_sources(scope, phase, outcome, transition=False, cleanup=False, lifo=False):
    exception = "unittest.SkipTest" if outcome == "skip" else "RuntimeError"
    cleanup_body = "    raise " + exception + "('same')\n"
    if scope == "class":
        hooks = "    @classmethod\n    def boom(cls):\n    " + cleanup_body
        if phase == "setup":
            hooks += "    @classmethod\n    def setUpClass(cls):\n"
            if cleanup:
                hooks += "        cls.addClassCleanup(cls.boom)\n" * (2 if lifo else 1)
            hooks += "        raise " + exception + "('setup')\n"
        else:
            hooks += "    @classmethod\n    def setUpClass(cls):\n"
            hooks += "        cls.addClassCleanup(cls.boom)\n" * (2 if lifo else 1) if cleanup else "        pass\n"
            if not cleanup:
                hooks += "    @classmethod\n    def tearDownClass(cls):\n        raise " + exception + "('teardown')\n"
        source = sample(hooks=hooks)
        if transition:
            source += "class ZNext(unittest.TestCase):\n    def test_two(self):\n        pass\n"
        return {"test_holder_a": source}
    before = "def boom():\n" + cleanup_body
    before += "def setUpModule():\n"
    if cleanup:
        before += "    unittest.addModuleCleanup(boom)\n" * (2 if lifo else 1)
    elif phase != "setup":
        before += "    pass\n"
    if phase == "setup":
        before += "    raise " + exception + "('setup')\n"
    elif not cleanup:
        before += "def tearDownModule():\n    raise " + exception + "('teardown')\n"
    sources = {"test_holder_a": sample(before=before)}
    if transition:
        sources["test_holder_z"] = sample()
    return sources


for scope in ("class", "module"):
    for outcome in ("error", "skip"):
        for phase, cleanup in (("setup", False), ("setup", True), ("teardown", False), ("teardown", True)):
            for transition in (False, True):
                key = f"holder_{scope}_{phase}_{outcome}_cleanup{int(cleanup)}_transition{int(transition)}"
                CATALOG[key] = holder_sources(scope, phase, outcome, transition, cleanup, lifo=cleanup)


DEPENDENCIES = {"inner_bridge": inner_bridge, "reentry_bridge": reentry_bridge}
DEPENDENCY_CODES = tuple((function, function.__code__) for function in DEPENDENCIES.values())
EXTRA_GLOBALS = {
    "outer_inner": {"inner_bridge", "INNER_BUNDLE", "INNER_OUTPUT"},
    "reentry": {"reentry_bridge", "REENTRY_BUNDLE", "REENTRY_OUTPUT"},
    "buffer_replace": {"CHANNEL"}, "input_change": {"MUTABLE_POLICY"},
}


def hashes(key):
    return {"scripts/testing/" + name + ".py": hashlib.sha256(raw.encode()).hexdigest()
            for name, raw in CATALOG[key].items()}
