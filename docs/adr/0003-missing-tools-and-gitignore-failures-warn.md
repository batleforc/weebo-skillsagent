# ADR-0003: Missing tools and .gitignore failures warn, never block an install

- Status: Accepted
- Date: 2026-10-15
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commits bbeb7d4 (`feat(wska): add doctor to check whether each skill can work`), 0b3f6e1 (`feat(wska): keep linked items out of the project's git`)

## Context

Recorded after the fact, from code comments in `crates/wska/src/app.rs`.

Items declare the tools they need in `vendor.toml` `[requires]`. A skill whose
tool is absent is still readable, and the tool may be installed later. After
linking, wska also rewrites its block of the project's `.gitignore`; by then
the links are already in place.

## Decision

`install` links every selected item whatever PATH holds, and reports missing
tools as warnings. A `.gitignore` wska cannot update is a warning too, never an
install failure. The PATH check runs in `app`, not in `plan::build`, so the
planner needs no PATH resolver.

## Alternatives considered

- **Refuse items whose tools are missing**: forces tools to be installed
  before the skills that explain them.
- **Fail the install on a `.gitignore` error**: reports failure for links that
  were in fact created.

## Consequences

- `wska doctor` is where a missing tool becomes an error (non-zero exit).
- Revisit if an item can do harm when run without its tools.
