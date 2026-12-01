# ADR-0006: judge never reports a failure it did not judge

- Status: Accepted
- Date: 2026-10-16
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commit d1c75d0 (`feat: judge CLI with rfc-ready and doc-review gates (agents B1)`); exit codes in `docs/content/docs/judge.md`

## Context

Recorded after the fact, from code comments in `judge/src/judge/backend.py`
and `judge/src/judge/cli.py`.

`judge` is a gate: CI and hooks read its exit code (0 pass, 1 fail, 2 error,
3 unjudged). Exit 1 means "the document failed the check". A crash, a
formatting bug or a model that cannot be reached says nothing about the
document.

## Decision

- Any `JudgeError` and any unexpected exception exit 2, rendering the report
  included: it happens inside the `try`.
- Transient API failures (rate limits, 5xx including 529, network) are left
  to the SDK's retries; once it gives up, the item is `unjudged` (exit 3).
  judge does not retry on its own.

## Alternatives considered

- **Let a crash exit 1**: a gate would read a bug as a failed document.
- **Retry in judge on top of the SDK**: duplicates the SDK's retry policy.

## Consequences

- A gate must treat 2 and 3 as "no verdict", never as pass or fail.
- `except Exception` in `cli.main` is deliberate (`noqa: BLE001`).
