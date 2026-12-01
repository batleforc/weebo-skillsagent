# ADR-0005: An unknown name in configuration is an error

- Status: Accepted
- Date: 2026-10-16
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commits 2b5d4a0 (`feat: add new skills`), a4dfb9a (`feat: Mise en place de nouveau skills et redir de skills`)

## Context

Recorded after the fact, from code comments in `crates/wska/src/app.rs`,
`item.rs` and `profile.rs`.

Several places name items by string: `wska sync <source>`, `vendor.toml`
`[requires]` keys, `profiles.toml` `[aliases]`. A name that matches nothing is
easy to miss: sync syncs nothing and reports Clean, a `[requires]` typo
disables the item's health check, an alias typo breaks the old name.

## Decision

Every such name is checked against what exists, and a name that matches
nothing fails loudly (`UnknownSource`, a scan error, a profile error) instead
of being ignored.

## Alternatives considered

- **Ignore unknown names**: a typo then reads as "everything is up to date".

## Consequences

- A new place that names items must do the same check.
