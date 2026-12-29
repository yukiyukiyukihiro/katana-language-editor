import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from policy_git_cases import GitFixtureTests as _GitFixtureTests
from policy_cases import LockfileAdoptionGitTests as _LockfileAdoptionGitTests
from policy_cases import PolicyFixtureTests as _PolicyFixtureTests


class GitFixtureTests(_GitFixtureTests, unittest.TestCase):
    pass


class LockfileAdoptionGitTests(_LockfileAdoptionGitTests, unittest.TestCase):
    pass


class PolicyFixtureTests(_PolicyFixtureTests, unittest.TestCase):
    pass


del _GitFixtureTests, _LockfileAdoptionGitTests, _PolicyFixtureTests


if __name__ == "__main__":
    unittest.main()
