#!/usr/bin/env python3
"""Audit rebrand.py's PRESERVE_CONTENT list against the tree it produces.

Every line that differs between rebrand(base) and the real fork tree is
checked: if re-applying the rebrand to the fork's line reproduces the
rebrand(base) line, then the only difference is a word the fork deliberately
kept as "codex" -- i.e. a preservation rule rebrand.py does not know about.

Run this whenever a sync surfaces surprising conflicts, or to re-derive the
rule set from scratch:

    python3 scripts/upstream_sync/check_rebrand_rules.py <rebranded-base> <fork-commit>

Tokens already covered by PRESERVE_CONTENT are filtered out, so a clean run
prints nothing. Anything it does print is a candidate rule -- judge each one:
external contract (add it) versus incidental prose (ignore it).
"""

from __future__ import annotations

import argparse
import collections
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from rebrand import PRESERVE_CONTENT, rebrand_text  # noqa: E402

TOKEN = re.compile(r"[A-Za-z0-9_.:/@-]*[Cc]odex[A-Za-z0-9_.:/@-]*")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rebranded_base", help="commit holding rebrand(merge base)")
    parser.add_argument("fork", help="commit holding the real fork tree")
    parser.add_argument("--repo", default=".", help="repository root")
    args = parser.parse_args()

    diff = subprocess.run(
        ["git", "-C", args.repo, "diff", "-U0", args.rebranded_base, args.fork],
        capture_output=True,
        text=True,
        check=True,
    ).stdout

    minus: list[str] = []
    plus: list[str] = []
    hits: collections.Counter[str] = collections.Counter()

    def flush() -> None:
        # Equal-length -/+ runs are in-place line rewrites; anything else is a
        # genuine content change rather than a rebrand difference.
        if len(minus) == len(plus):
            for old, new in zip(minus, plus):
                if "codex" in new.lower() and rebrand_text(new) == old:
                    covered = {
                        span.group(0).lower() for span in PRESERVE_CONTENT.finditer(new)
                    }
                    for token in TOKEN.findall(new):
                        lowered = token.lower()
                        if "codex" not in lowered:
                            continue
                        if any(known in lowered for known in covered):
                            continue
                        hits[token] += 1
        minus.clear()
        plus.clear()

    for line in diff.splitlines():
        if line.startswith(("@@", "diff ", "index ")):
            flush()
        elif line.startswith(("---", "+++")):
            continue
        elif line.startswith("-"):
            minus.append(line[1:])
        elif line.startswith("+"):
            plus.append(line[1:])
        else:
            flush()
    flush()

    for token, count in hits.most_common():
        print(f"{count:5d}  {token}")
    print(f"candidate rules: {len(hits)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
