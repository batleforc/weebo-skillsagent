# ADR-0001: wska re-checks a link's ownership at apply time, not only at plan time

- Status: Accepted
- Date: 2026-10-15
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commit dcf1798 (`fix(wska): gate installers behind a flag and re-check ownership on unlink`)

## Context

Recorded after the fact, from a code comment in `crates/wska/src/apply.rs`.

`wska install` first builds a plan (`plan::build`), classifying every path in
the target with `ownership::classify`, then applies it. Between the two steps
the path can be replaced by something wska does not own: a hand-written skill,
or a link pointing outside wska's repos. wska only ever removes what it owns.

## Decision

Before removing a link, `apply` classifies the path again and removes it only
if it is still an owned link. The plan-time classification is never trusted
for a removal.

## Alternatives considered

- **Trust the plan**: one classification per path, but a path that turned
  foreign in the window would be deleted. Not acceptable for a tool that
  writes into the user's `.claude/`.

## Consequences

- One extra `symlink_metadata` per removal.
- Covered by `unlink_leaves_a_path_that_turned_foreign_since_planning`.
- Revisit only if apply and plan become a single atomic operation.
