#!/usr/bin/env python3
"""Resolve the mechanical conflicts produced by an upstream sync merge.

Three passes, in the order the sync runbook applies them:

  imports  Union both sides of a conflict whose hunks are only `use` statements.
           The rebrand moves `CodexFoo` (sorted under "C") to `JarvisFoo`
           (sorted under "J"), so upstream edits to the same import block
           conflict constantly. `just fmt` restores canonical ordering after.

  dedup    Drop duplicate `use` statements that the union reintroduced. Brace
           depth is tracked because two identical imports are only redundant
           when they share a scope: one inside a test fn is independent of one
           at module level.

  side     Take `ours` or `theirs` wholesale, for conflicts that need a call
           rather than a union (generated fixtures, rustfmt rewraps).
"""

from __future__ import annotations

import argparse
import re
from pathlib import Path

START = re.compile(r"^<<<<<<< ")
MID = re.compile(r"^=======\s*$")
END = re.compile(r"^>>>>>>> ")

USE_LINE = re.compile(r"^\s*(pub\s*(\([^)]*\))?\s+)?use\s+[^;]+;\s*$")
ATTR = re.compile(r"^\s*#\[")


def split_hunks(lines: list[str]) -> list[tuple[int, int, list[str], list[str]]]:
    """Return (start, end, ours, theirs) for each conflict hunk."""
    hunks = []
    index = 0
    while index < len(lines):
        if START.match(lines[index]):
            start = index
            ours: list[str] = []
            theirs: list[str] = []
            index += 1
            while index < len(lines) and not MID.match(lines[index]):
                ours.append(lines[index])
                index += 1
            index += 1
            while index < len(lines) and not END.match(lines[index]):
                theirs.append(lines[index])
                index += 1
            hunks.append((start, index, ours, theirs))
        index += 1
    return hunks


def is_import_only(lines: list[str]) -> bool:
    """True when a side holds only `use` statements. An empty side counts."""
    return all(USE_LINE.match(line) for line in lines if line.strip())


def resolve_imports(path: Path, apply: bool) -> tuple[int, int]:
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    hunks = split_hunks(lines)
    if not hunks:
        return 0, 0

    resolved = 0
    rebuilt: list[str] = []
    cursor = 0
    for start, end, ours, theirs in hunks:
        rebuilt.extend(lines[cursor:start])
        if is_import_only(ours) and is_import_only(theirs):
            seen: set[str] = set()
            union: list[str] = []
            for line in ours + theirs:
                key = line.strip()
                if key and key not in seen:
                    seen.add(key)
                    union.append(line if line.endswith("\n") else line + "\n")
            union.sort()
            rebuilt.extend(union)
            resolved += 1
        else:
            rebuilt.extend(lines[start : end + 1])
        cursor = end + 1
    rebuilt.extend(lines[cursor:])

    if apply and resolved:
        path.write_text("".join(rebuilt), encoding="utf-8")
    return len(hunks), resolved


def depth_delta(line: str) -> int:
    """Net brace depth change, ignoring comments, strings and char literals."""
    delta = 0
    index = 0
    length = len(line)
    while index < length:
        char = line[index]
        if char == "/" and index + 1 < length and line[index + 1] == "/":
            break
        if char == '"':
            index += 1
            while index < length:
                if line[index] == "\\":
                    index += 2
                    continue
                if line[index] == '"':
                    break
                index += 1
        elif char == "'":
            if index + 1 < length and line[index + 1] == "\\":
                index += 3
        elif char == "{":
            delta += 1
        elif char == "}":
            delta -= 1
        index += 1
    return delta


def dedup(path: Path) -> int:
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    scopes: list[set[str]] = [set()]
    out: list[str] = []
    removed = 0

    for index, line in enumerate(lines):
        if USE_LINE.match(line):
            previous = next(
                (lines[j] for j in range(index - 1, -1, -1) if lines[j].strip()), ""
            )
            # A cfg-gated repeat is meaningful; only drop unattributed ones.
            if not ATTR.match(previous):
                key = line.strip()
                if key in scopes[-1]:
                    removed += 1
                    continue
                scopes[-1].add(key)
            out.append(line)
            continue

        out.append(line)
        delta = depth_delta(line)
        for _ in range(delta):
            scopes.append(set())
        for _ in range(-delta):
            if len(scopes) > 1:
                scopes.pop()

    if removed:
        path.write_text("".join(out), encoding="utf-8")
    return removed


def take_side(path: Path, side: str) -> int:
    lines = path.read_text(encoding="utf-8").splitlines(keepends=True)
    hunks = split_hunks(lines)
    if not hunks:
        return 0

    out: list[str] = []
    cursor = 0
    for start, end, ours, theirs in hunks:
        out.extend(lines[cursor:start])
        if side == "ours":
            out.extend(ours)
        elif side == "theirs":
            out.extend(theirs)
        else:
            seen = {line.strip() for line in ours}
            out.extend(ours)
            out.extend(line for line in theirs if line.strip() not in seen)
        cursor = end + 1
    out.extend(lines[cursor:])

    path.write_text("".join(out), encoding="utf-8")
    return len(hunks)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["imports", "dedup", "side"])
    parser.add_argument("paths", nargs="+")
    parser.add_argument(
        "--apply",
        action="store_true",
        help="write changes (imports mode reports only without it)",
    )
    parser.add_argument(
        "--side",
        choices=["ours", "theirs", "union"],
        help="which side to keep in side mode",
    )
    args = parser.parse_args()

    paths = [Path(name) for name in args.paths]

    if args.mode == "imports":
        total = auto = 0
        remaining: list[str] = []
        for path in paths:
            hunks, resolved = resolve_imports(path, args.apply)
            total += hunks
            auto += resolved
            if hunks - resolved:
                remaining.append(f"{hunks - resolved:3d}  {path}")
        print(f"hunks={total} auto_resolved={auto} remaining={total - auto}")
        for line in remaining:
            print(line)
        return 0

    if args.mode == "dedup":
        total = 0
        for path in paths:
            if path.suffix == ".rs" and path.is_file():
                count = dedup(path)
                if count:
                    total += count
                    print(f"{count:3d} duplicate use(s) removed: {path}")
        print(f"total duplicates removed: {total}")
        return 0

    if not args.side:
        parser.error("side mode requires --side")
    for path in paths:
        print(f"{take_side(path, args.side):3d} hunk(s) -> {args.side}: {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
