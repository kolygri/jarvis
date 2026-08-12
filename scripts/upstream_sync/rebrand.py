#!/usr/bin/env python3
"""Apply this fork's Codex -> Jarvis rebrand to a checked-out tree, in place.

Used by the upstream sync workflow (see README.md in this directory). The
transform is deliberately mechanical: it is applied to *both* the upstream
merge base and upstream HEAD, so a three-way merge cancels out the rebrand and
leaves only genuinely overlapping edits to resolve.

The consequence is that this script does not need to reproduce every judgement
call in the original rebrand commit -- anything it gets "wrong" is restored by
the ours-side of that merge. What it *must* get right is PRESERVE_CONTENT:
those spans are contracts with systems outside this fork, and new upstream code
referencing them would be silently corrupted rather than surfaced as a conflict.
"""

from __future__ import annotations

import argparse
import os
import re
import sys

# Path segments that must keep the word "codex".
PRESERVE_SEGMENT = re.compile(
    r"""(
        gpt[-_.0-9a-z]*[-_]codex   # model-name prompt/template files
      | codex-self-knowledge\.md
      | fetch-codex-manual\.mjs
      | codex_cli_bin
    )""",
    re.IGNORECASE | re.VERBOSE,
)

# Content spans that must keep the word "codex". These are external contracts:
# renaming them compiles cleanly and fails at runtime.
PRESERVE_CONTENT = re.compile(
    r"""(
        gpt[-_.0-9a-z]*[-_]codex[-_a-z0-9]*   # wire-protocol model identifiers
      | x-codex-[a-z-]*                       # request headers sent to the backend
      | x-openai-internal-codex-[a-z-]*       # internal Responses API header
      | codex\.rate_limits                    # Responses API event kind
      | codex\.response\.metadata
      | (?-i:CODEX_SANDBOX)                   # sandbox env-var contract (AGENTS.md)
      | codex://                              # Codex desktop app URL scheme
      | Codex\.app | Volumes/Codex            # external macOS app bundle
      | www\.codex\.com
      | backend-api/codex                     # ChatGPT backend routes
      | /api/codex
      | codex/analytics-events
      | (chatgpt|openai)\.com/codex           # live OpenAI/ChatGPT URLs
      | chatgpt\.com/codex-backend
      | openai/codex                          # upstream repository references
      | com\.openai\.codex                    # macOS bundle identifier
      | openai-codex-cli-bin                  # published upstream PyPI/npm artifact
      | codex_cli_bin
      | codex-python-runtime
      | codex-self-knowledge
      | fetch-codex-manual
      | mbolin491/codex-bazel                 # externally hosted RBE image
    )""",
    re.IGNORECASE | re.VERBOSE,
)

CODEX = re.compile(r"codex", re.IGNORECASE)

# Upstream attribution that must never be rewritten.
SKIP_CONTENT = {"LICENSE", "NOTICE"}

SKIP_DIRS = {".git"}


def swap(match: re.Match[str]) -> str:
    word = match.group(0)
    if word.isupper():
        return "JARVIS"
    if word[0].isupper():
        return "Jarvis"
    return "jarvis"


def rebrand_text(text: str) -> str:
    """Case-preserving codex -> jarvis, leaving PRESERVE_CONTENT spans intact."""
    out: list[str] = []
    pos = 0
    for keep in PRESERVE_CONTENT.finditer(text):
        out.append(CODEX.sub(swap, text[pos : keep.start()]))
        out.append(keep.group(0))
        pos = keep.end()
    out.append(CODEX.sub(swap, text[pos:]))
    return "".join(out)


def rebrand_segment(segment: str) -> str:
    if PRESERVE_SEGMENT.search(segment):
        return segment
    return CODEX.sub(swap, segment)


def rebrand_path(relpath: str) -> str:
    return "/".join(rebrand_segment(part) for part in relpath.split("/"))


def is_binary(blob: bytes) -> bool:
    return b"\0" in blob[:8192]


def rebrand_tree(root: str) -> tuple[int, int]:
    """Rewrite and rename everything under `root`. Returns (files, renames)."""
    renames: list[tuple[str, str]] = []
    changed = 0

    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
        for name in filenames:
            # In a linked worktree `.git` is a file pointing at the real gitdir.
            if name == ".git" and dirpath == root:
                continue

            abspath = os.path.join(dirpath, name)
            relpath = os.path.relpath(abspath, root)

            if os.path.islink(abspath):
                target = os.readlink(abspath)
                new_target = rebrand_text(target)
                if new_target != target:
                    os.remove(abspath)
                    os.symlink(new_target, abspath)
                new_rel = rebrand_path(relpath)
                if new_rel != relpath:
                    renames.append((relpath, new_rel))
                continue

            if os.path.basename(relpath) not in SKIP_CONTENT:
                with open(abspath, "rb") as handle:
                    blob = handle.read()
                if not is_binary(blob):
                    try:
                        text = blob.decode("utf-8")
                    except UnicodeDecodeError:
                        text = None
                    if text is not None:
                        new_text = rebrand_text(text)
                        if new_text != text:
                            mode = os.stat(abspath).st_mode
                            with open(
                                abspath, "w", encoding="utf-8", newline=""
                            ) as handle:
                                handle.write(new_text)
                            os.chmod(abspath, mode)
                            changed += 1

            new_rel = rebrand_path(relpath)
            if new_rel != relpath:
                renames.append((relpath, new_rel))

    # Deepest paths first so parent directories move cleanly.
    for old_rel, new_rel in sorted(
        renames, key=lambda pair: pair[0].count("/"), reverse=True
    ):
        old_abs = os.path.join(root, old_rel)
        new_abs = os.path.join(root, new_rel)
        if old_abs == new_abs or not os.path.lexists(old_abs):
            continue
        os.makedirs(os.path.dirname(new_abs), exist_ok=True)
        os.rename(old_abs, new_abs)

    for dirpath, _dirnames, _filenames in os.walk(root, topdown=False):
        if os.path.basename(dirpath) in SKIP_DIRS:
            continue
        if dirpath != root and not os.listdir(dirpath):
            os.rmdir(dirpath)

    return changed, len(renames)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tree", help="root of the checkout to rewrite in place")
    args = parser.parse_args()

    changed, renamed = rebrand_tree(args.tree)
    print(f"rewrote {changed} files, renamed {renamed} paths", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
