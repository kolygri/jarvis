# Upstream sync

Tooling for pulling `openai/codex` changes into this fork.

## Why not just `git merge`

This fork is a case-preserving rename of upstream: `codex-rs/` -> `jarvis-rs/`,
`codex-core` -> `jarvis-core`, `CODEX_HOME` -> `JARVIS_HOME`, and so on. A
direct merge conflicts on essentially every line the rename touched, which for
a few hundred upstream commits means tens of thousands of conflicting lines.

Instead, apply the **same** rebrand to both sides and merge those:

```
RB = rebrand(merge base)      RU = rebrand(upstream HEAD)

git merge-tree --merge-base=RB <ours> RU
```

Because both sides receive an identical transform, the rename cancels out and
only genuinely overlapping edits conflict. The 212-commit sync in #2 collapsed
from ~71k changed lines to 102 conflicted files, most of them import ordering.

A useful consequence: `rebrand.py` does not have to reproduce every judgement
call from the original rebrand commit. Anything it gets "wrong" is restored by
the ours-side of the merge, because our tree already holds the intended text.

## What the rebrand must get right

The exception: **spans that are contracts with systems outside this fork.**
Upstream code that references them is often *new*, so it does not conflict, and
a wrong rename lands silently and fails at runtime. These live in
`PRESERVE_CONTENT` in `rebrand.py`:

| Preserved | Why |
| --- | --- |
| `x-codex-*` request headers | Sent to the ChatGPT/Responses backend |
| `codex.rate_limits` | Responses API event kind, matched by string |
| `/backend-api/codex`, `/api/codex` | Backend routes |
| `gpt-*-codex*` | Model identifiers on the wire |
| `CODEX_SANDBOX`, `CODEX_SANDBOX_NETWORK_DISABLED` | Sandbox contract (see `AGENTS.md`) |
| `openai/codex`, `*.openai.com/codex` | Upstream repo and release URLs |
| `com.openai.codex`, `Codex.app`, `codex://` | External macOS app identity |
| `openai-codex-cli-bin`, `codex_cli_bin` | Published upstream artifacts |

When this works, upstream's *new* code inherits the convention automatically.
In #2 upstream added a routing-hint header and it landed correctly as
`X_JARVIS_ROUTING_HINT_HEADER = "x-codex-routing-hint"` with no manual edit.

Re-derive the list any time with `check_rebrand_rules.py` (below).

## Running a sync

```bash
python3 scripts/upstream_sync/sync_upstream.py --fetch
```

Prints the merge base, how many upstream commits are pending, the two rebranded
commits, the merged tree and the conflict list. It also checks the transform
cancelled out: the rebranded delta must cover the same file count and deletion
count as the raw upstream delta. Insertion counts can differ slightly — a
preserved span sometimes makes an upstream-changed line identical on both
sides — but a differing *file* count means the rebrand is corrupting content.

Note the merged tree hash is not reproducible across runs: `git merge-tree`
writes the theirs-side commit OID into the `>>>>>>>` conflict markers, and the
scratch rebrand commits get fresh OIDs each time. The conflict set is stable.

Then materialise the tree and work through the conflicts:

```bash
git read-tree -u --reset <merged-tree>
FILES=$(grep -rl '^<<<<<<< ' --include='*' . | grep -v '^./.git/')

# 1. union import-only conflicts (report first, then apply)
python3 scripts/upstream_sync/resolve_conflicts.py imports $FILES
python3 scripts/upstream_sync/resolve_conflicts.py imports --apply $FILES

# 2. drop duplicates the union reintroduced
python3 scripts/upstream_sync/resolve_conflicts.py dedup $FILES

# 3. take a side where a union makes no sense
python3 scripts/upstream_sync/resolve_conflicts.py side --side theirs <paths>
```

Resolve whatever is left by hand, then build and repair stale imports until the
log is clean — upstream relocates types, and our side keeps importing the old
path:

```bash
cd jarvis-rs && cargo check --workspace --all-targets --message-format short 2>&1 | tee /tmp/check.log
python3 ../scripts/upstream_sync/fix_stale_imports.py /tmp/check.log --repo .. --ref <rebranded-upstream>
```

Finally:

```bash
just fmt          # restores canonical import ordering after the unions
just test
```

## Things that bite

- **Generated artifacts** — regenerate, do not hand-merge. `Cargo.lock`
  (reset to upstream's, let cargo reconcile), app-server schema fixtures
  (`jarvis-rs/app-server-protocol/scripts/write_schema_fixtures.py`, both
  with and without `--experimental`), `just write-config-schema`,
  `just write-hooks-schema`.
- **Fixed-width snapshots** — `JARVIS_` is one character longer than `CODEX_`,
  so rendered TUI snapshots shift padding. Re-record with `cargo insta`
  rather than editing.
- **rustfmt rewrapping** — identifier length changes move line breaks, which
  looks like a conflict but is not. Prefer the upstream side and let
  `just fmt` settle it.
- **Test helper binaries** — run the full `just test`, not `-p <crate>`.
  Scoped runs skip helper binaries such as `test_stdio_server` and produce
  large, misleading failure counts.
- **V8** — upstream pins a prebuilt `rusty_v8`. Local builds need the same
  archive CI uses:

  ```bash
  version=$(python3 .github/scripts/rusty_v8_bazel.py resolved-v8-crate-version)
  base=https://github.com/openai/codex/releases/download/rusty-v8-v${version}
  # fetch librusty_v8_ptrcomp_sandbox_release_<target>.a.gz and src_binding_...rs
  export RUSTY_V8_ARCHIVE=... RUSTY_V8_SRC_BINDING_PATH=...
  ```

  With a single archive exported this way, `jarvis-v8-poc`'s
  `sandbox_feature_matches_linked_v8` fails by construction; that crate does
  not enable the `sandbox` feature.

## Auditing the rebrand rules

```bash
python3 scripts/upstream_sync/check_rebrand_rules.py <rebranded-base> <our-commit>
```

Reports words the fork kept as "codex" that `PRESERVE_CONTENT` does not cover.
A clean run prints nothing. Treat each hit as a question: is it an external
contract (add a rule) or incidental prose (leave it to the merge)?
