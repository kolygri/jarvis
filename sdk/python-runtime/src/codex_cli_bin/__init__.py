import json
import os
from pathlib import Path

PACKAGE_NAME = "openai-codex-cli-bin"

# This wheel's contents are staged by two different real pipelines: this
# fork's own rust-release.yml packages a freshly-built binary into a
# "jarvis"-branded layout (see scripts/jarvis_package/layout.py), while
# sdk/python/_runtime_setup.py downloads the pinned upstream openai/codex
# release, which is "codex"-branded. Resolve the layout from whichever
# metadata file is actually bundled instead of hardcoding one brand.
_METADATA_FILENAMES = ("jarvis-package.json", "codex-package.json")


def bundled_package_dir() -> Path:
    path = Path(__file__).resolve().parent
    if _find_metadata_path(path) is None:
        raise FileNotFoundError(
            f"{PACKAGE_NAME} is installed but missing its package metadata "
            f"(expected one of {_METADATA_FILENAMES}) at {path}"
        )
    return path


def _find_metadata_path(path: Path) -> Path | None:
    for filename in _METADATA_FILENAMES:
        candidate = path / filename
        if candidate.is_file():
            return candidate
    return None


def _package_metadata() -> dict:
    path = bundled_package_dir()
    metadata_path = _find_metadata_path(path)
    assert metadata_path is not None  # guaranteed by bundled_package_dir()
    return json.loads(metadata_path.read_text(encoding="utf-8"))


def bundled_codex_path() -> Path:
    entrypoint = _package_metadata().get("entrypoint")
    if entrypoint:
        path = bundled_package_dir() / entrypoint
    else:
        exe = "codex.exe" if os.name == "nt" else "codex"
        path = bundled_package_dir() / "bin" / exe
    if not path.is_file():
        raise FileNotFoundError(
            f"{PACKAGE_NAME} is installed but missing its packaged codex binary at {path}"
        )
    return path


def bundled_path_dir() -> Path | None:
    path_dir = _package_metadata().get("pathDir", "codex-path")
    path = bundled_package_dir() / path_dir
    return path if path.is_dir() else None


__all__ = [
    "PACKAGE_NAME",
    "bundled_codex_path",
    "bundled_package_dir",
    "bundled_path_dir",
]
