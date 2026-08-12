#!/usr/bin/env python3
"""Prepare an upstream Codex sync: rebrand both sides and merge three-way.

Automates the mechanical half of the workflow described in README.md:

  1. resolve the merge base between this fork and upstream
  2. build rebrand(base) and rebrand(upstream) as throwaway commits
  3. `git merge-tree` them against our HEAD, using rebrand(base) as the base
  4. check the transform stayed faithful, and report the conflicts

It stops there. Materialising the tree and resolving conflicts is left to the
operator, because that is where judgement is required.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

REBRAND = Path(__file__).resolve().parent / "rebrand.py"


def git(*args: str, repo: str = ".", check: bool = True) -> str:
    result = subprocess.run(
        ["git", "-C", repo, *args], capture_output=True, text=True, check=check
    )
    return result.stdout.strip()


def rebranded_commit(repo: str, ref: str, workdir: str, label: str) -> str:
    """Check `ref` out into a scratch worktree, rebrand it, and commit."""
    print(f"  preparing {label} from {ref[:12]}...", file=sys.stderr)
    git("worktree", "add", "--detach", workdir, ref, repo=repo)
    subprocess.run([sys.executable, str(REBRAND), workdir], check=True)
    git("add", "-A", repo=workdir)
    git(
        "-c",
        "user.name=upstream-sync",
        "-c",
        "user.email=upstream-sync@localhost",
        "commit",
        "-q",
        "-m",
        f"rebrand({label})",
        repo=workdir,
    )
    return git("rev-parse", "HEAD", repo=workdir)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--upstream",
        default="https://github.com/openai/codex.git",
        help="upstream remote URL or an already-fetched ref",
    )
    parser.add_argument(
        "--upstream-ref", default="refs/remotes/upstream/main", help="upstream ref"
    )
    parser.add_argument("--ours", default="HEAD", help="our side of the merge")
    parser.add_argument("--repo", default=".", help="repository root")
    parser.add_argument(
        "--fetch", action="store_true", help="fetch upstream before syncing"
    )
    args = parser.parse_args()

    repo = args.repo

    if args.fetch:
        print(f"fetching {args.upstream}...", file=sys.stderr)
        git("fetch", "--quiet", args.upstream, f"main:{args.upstream_ref}", repo=repo)

    ours = git("rev-parse", args.ours, repo=repo)
    upstream = git("rev-parse", args.upstream_ref, repo=repo)
    base = git("merge-base", ours, upstream, repo=repo)
    behind = git("rev-list", "--count", f"{base}..{upstream}", repo=repo)

    print(f"ours     {ours[:12]}")
    print(f"upstream {upstream[:12]}")
    print(f"base     {base[:12]}  ({behind} upstream commits to take)")
    if behind == "0":
        print("already up to date")
        return 0

    with tempfile.TemporaryDirectory(prefix="upstream-sync-") as tmp:
        base_dir = str(Path(tmp) / "base")
        up_dir = str(Path(tmp) / "upstream")
        try:
            rebranded_base = rebranded_commit(repo, base, base_dir, "base")
            rebranded_upstream = rebranded_commit(repo, upstream, up_dir, "upstream")
        finally:
            for path in (base_dir, up_dir):
                git("worktree", "remove", "--force", path, repo=repo, check=False)

    # The transform is only safe if it cancels out. File and deletion counts
    # must match the raw upstream delta; insertion counts can differ slightly,
    # because a preserved span sometimes leaves an upstream-changed line
    # identical on both sides.
    raw = git("diff", "--shortstat", base, upstream, repo=repo)
    rebranded = git(
        "diff", "--shortstat", rebranded_base, rebranded_upstream, repo=repo
    )
    print(f"\nupstream delta      {raw}")
    print(f"rebranded delta     {rebranded}")
    if raw.split()[0] != rebranded.split()[0]:
        print("WARNING: file counts differ; the rebrand is not cancelling out")

    merge = subprocess.run(
        [
            "git",
            "-C",
            repo,
            "merge-tree",
            "--write-tree",
            f"--merge-base={rebranded_base}",
            ours,
            rebranded_upstream,
        ],
        capture_output=True,
        text=True,
    )
    lines = merge.stdout.split("\0")
    tree = lines[0].splitlines()[0] if lines and lines[0] else ""
    conflicts = sorted(
        {
            entry.split("\t", 1)[1]
            for entry in "\n".join(lines).splitlines()
            if "\t" in entry and entry[:6].isdigit()
        }
    )

    print(f"\nrebranded base      {rebranded_base}")
    print(f"rebranded upstream  {rebranded_upstream}")
    print(f"merged tree         {tree}")
    print(f"conflicted files    {len(conflicts)}")
    for path in conflicts:
        print(f"  {path}")

    print(
        f"\nNext: git read-tree -u --reset {tree}    # then resolve, per README.md",
        file=sys.stderr,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
