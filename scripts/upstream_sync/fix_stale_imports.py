#!/usr/bin/env python3
"""Repair stale `use` statements after an upstream sync merge.

When upstream relocates a type, our side keeps importing the old path and the
merge preserves both. rustc reports E0432; this consumes that output and either
drops the stale import (the file already imports the symbol from its new home)
or rewrites it to the path upstream uses.

Also drops imports rustc reports as unused, which the conflict union can
reintroduce.

Feed it a build log, e.g.:

    cargo check --workspace --all-targets --message-format short 2>&1 | tee check.log
    python3 scripts/upstream_sync/fix_stale_imports.py check.log --ref <rebranded-upstream>

Re-run the build and the script until the log is clean; each pass can uncover
imports that were masked by an earlier error.
"""

from __future__ import annotations

import argparse
import re
import subprocess
from collections import defaultdict
from pathlib import Path

UNRESOLVED = re.compile(
    r"^(?P<file>\S+?):(?P<line>\d+):\d+: error\[E0432\]: unresolved import `(?P<path>[^`]+)`"
)
UNUSED = re.compile(r"^(?P<file>\S+?):(?P<line>\d+):\d+: warning: unused import")
USE_LINE = re.compile(r"^\s*(pub\s*(\([^)]*\))?\s+)?use\s+[^;]+;\s*$")


def upstream_import(repo: Path, ref: str, relpath: str, symbol: str) -> str | None:
    """How the rebranded-upstream tree imports `symbol` in this file, if at all."""
    try:
        blob = subprocess.run(
            ["git", "-C", str(repo), "show", f"{ref}:{relpath}"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    except subprocess.CalledProcessError:
        return None
    for line in blob.splitlines():
        stripped = line.strip()
        if stripped.startswith("use ") and stripped.endswith(f"::{symbol};"):
            return stripped
    return None


def fix_unresolved(
    repo: Path, root: Path, ref: str | None, log: str
) -> tuple[int, int]:
    errors: dict[Path, list[tuple[int, str]]] = defaultdict(list)
    for record in log.splitlines():
        match = UNRESOLVED.match(record)
        if match:
            path = root / match.group("file")
            entry = (int(match.group("line")), match.group("path"))
            if entry not in errors[path]:
                errors[path].append(entry)

    dropped = rewritten = 0
    for path, entries in errors.items():
        lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
        relpath = str(path.relative_to(repo))
        for number, bad_path in sorted(entries, reverse=True):
            index = number - 1
            if index >= len(lines) or "use " not in lines[index]:
                continue
            symbol = bad_path.rsplit("::", 1)[-1]
            indent = re.match(r"\s*", lines[index]).group(0)
            others = [
                text
                for position, text in enumerate(lines)
                if position != index
                and text.strip().startswith("use ")
                and text.strip().endswith(f"::{symbol};")
            ]
            if others:
                del lines[index]
                dropped += 1
                continue
            replacement = upstream_import(repo, ref, relpath, symbol) if ref else None
            if replacement:
                lines[index] = f"{indent}{replacement}\n"
                rewritten += 1
            else:
                del lines[index]
                dropped += 1
        path.write_text("".join(lines), encoding="utf-8")
    return dropped, rewritten


def drop_unused(root: Path, log: str) -> int:
    targets: dict[Path, set[int]] = defaultdict(set)
    for record in log.splitlines():
        match = UNUSED.match(record)
        if match:
            targets[root / match.group("file")].add(int(match.group("line")))

    removed = 0
    for path, numbers in targets.items():
        if not path.is_file():
            continue
        lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
        out = []
        for index, line in enumerate(lines, start=1):
            if index in numbers and USE_LINE.match(line):
                removed += 1
                continue
            out.append(line)
        path.write_text("".join(out), encoding="utf-8")
    return removed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", help="cargo check output, --message-format short")
    parser.add_argument("--repo", default=".", help="repository root")
    parser.add_argument(
        "--crate-root",
        default="jarvis-rs",
        help="directory cargo paths are relative to",
    )
    parser.add_argument(
        "--ref",
        help="rebranded-upstream commit used to look up relocated import paths",
    )
    args = parser.parse_args()

    repo = Path(args.repo).resolve()
    root = repo / args.crate_root
    log = Path(args.log).read_text(encoding="utf-8")

    dropped, rewritten = fix_unresolved(repo, root, args.ref, log)
    unused = drop_unused(root, log)
    print(f"stale imports dropped={dropped} rewritten={rewritten} unused={unused}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
