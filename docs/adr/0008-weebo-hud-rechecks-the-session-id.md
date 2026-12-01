# ADR-0008: weebo-hud re-checks the session id on every save and render

- Status: Accepted
- Date: 2026-10-24
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commit b1c9137 (`feat(weebo-hud): wska status line and the weebo-hud resume pane`)

## Context

Recorded after the fact, from code comments in
`mods/weebo-hud/hooks/register.tsx`.

The resume pane keeps its notes in an atom and persists them in the store
under the session id. `/clear` and an in-REPL `/resume` change the session id
without a `session.start` event, so the atom can hold another session's notes.

## Decision

Every save compares the current session id with the one the atom was loaded
for (`ctx.synced`) and reloads first when they differ; parallel saves share
one reload (`ready`). Notes are always persisted under the session they were
loaded for. Render does the same check and, on a mismatch, draws the current
session's stored notes without writing any state.

## Alternatives considered

- **Reload on `session.start` only**: misses `/clear` and `/resume`, and then
  writes one session's notes under another's key.

## Consequences

- One `session.id()` call per save and render.
- Covered by the `/clear` and `/resume` cases in `tests/pane.test.tsx`.
