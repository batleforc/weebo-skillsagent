# ADR-0002: Link ownership is compared on canonical paths

- Status: Accepted
- Date: 2026-10-20
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commits 9ee97d5 (`feat(wska): resolve install targets for project and user scope`), 200012e (`feat: further improve handling of gemini`)

## Context

Recorded after the fact, from code comments in `crates/wska/src/app.rs` and
`crates/wska/src/target.rs`.

A link counts as wska's when it points into one of wska's items repos. The
comparison is a path prefix check. A symlinked `~/.claude`, a repo reached
through a symlink, or the macOS temp dir behind `/private` make the same place
spell two ways, and then nothing classifies as already-correct.

## Decision

Every ownership comparison base is canonical: the items repos are
canonicalized once, up front (`target::repo_root`), and target directories are
canonicalized when they exist, or through their deepest existing ancestor when
they do not yet. Link targets are normalized lexically (`ownership::normalize`)
so a relative link is comparable to an absolute repo path.

## Alternatives considered

- **Compare paths as written**: breaks as soon as one side is behind a symlink.
- **Canonicalize link targets too**: impossible for a dangling link, which is
  exactly the case `OwnedDangling` must detect.

## Consequences

- Any new comparison base must be canonical as well, or classification
  silently degrades to "foreign".
