"""Repository-local exclusive fixture paths, derived from this module's location."""

from pathlib import Path
import tempfile

from .common import InventoryError


def repo_root():
    module = Path(__file__).resolve(strict=True)
    for ancestor in module.parents:
        if ancestor / "scripts/testing/runner_platform" / module.name == module:
            return ancestor
    raise InventoryError("callback_module_not_in_repository_package")


def fixture_parent(*, create=False):
    root = repo_root()
    current = root
    for name in ("tmp", "acceptance", "native-callback-unit"):
        current = current / name
        if current.is_symlink():
            raise InventoryError("callback_fixture_symlink")
        if create:
            current.mkdir(exist_ok=True)
        if current.exists() and not current.is_dir():
            raise InventoryError("callback_fixture_not_directory")
        if not current.resolve().is_relative_to(root):
            raise InventoryError("callback_fixture_outside_repository")
    return current


def is_fixture_root(root):
    path = Path(root)
    parent = fixture_parent()
    return (not path.is_symlink() and path.is_dir() and path == path.resolve(strict=True)
            and path.parent == parent and path != parent)


def new_fixture_root(prefix):
    if not prefix or any(char not in "abcdefghijklmnopqrstuvwxyz0123456789-_" for char in prefix):
        raise InventoryError("callback_fixture_prefix")
    parent = fixture_parent(create=True)
    root = Path(tempfile.mkdtemp(prefix=prefix, dir=parent))
    if not is_fixture_root(root):
        raise InventoryError("callback_fixture_exclusive_root")
    return root
