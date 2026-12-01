# ADR-0004: A locally patched vendored skill is never overwritten by sync

- Status: Accepted
- Date: 2026-10-15
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commits be1f719 (`feat(wska): sync vendored sources with patch detection`), 1debce0 (`fix(wska): don't advance commit on patch, copy-then-rename on fast-forward`)

## Context

Recorded after the fact, from code comments in `crates/wska/src/sync.rs`.

`vendor.toml` records, per vendored source, the upstream `commit` and a hash
per skill. A skill whose local hash differs from the recorded one has been
edited here on purpose.

## Decision

`wska sync` never overwrites a patched skill. It keeps the recorded hash, so
the next sync still sees the patch, and it does not advance the source's
`commit` when any of its skills is patched: the tree is not at the new commit.
`--check` reports a patch but never fails on it.

## Alternatives considered

- **Overwrite and let git show the loss**: silently drops the author's edit.
- **Fail `--check` on a patch**: `task audit` would stay red for anyone who
  patches anything.

## Consequences

- A patched skill stops receiving upstream updates until the patch is dropped
  or upstreamed.
- Covered by `patched_skill_does_not_advance_the_recorded_commit`.
