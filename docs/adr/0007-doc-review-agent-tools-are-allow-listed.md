# ADR-0007: The doc-review agent runs with an allow-list of tools and everything else denied

- Status: Accepted
- Date: 2026-10-16
- Deciders: Max Batleforc
- Supersedes: —
- Superseded by: —
- Related: commit d1c75d0 (`feat: judge CLI with rfc-ready and doc-review gates (agents B1)`)

## Context

Recorded after the fact, from a code comment in
`judge/src/judge/doc_review.py`.

`judge doc-review` runs a Claude Code agent over a diff. That diff is written
by the PR author, so its content can try to steer the agent. The agent needs
Bash to read history (`git diff`, `git log`, `git ls-files`).

## Decision

The agent is started with `--tools Read,Grep,Glob,Bash`, an `--allowedTools`
list that pre-approves only Read, Grep, Glob and the three git commands, and
`--permission-mode dontAsk`, which denies everything else whatever
`defaultMode` the user's settings carry. The prompt is passed on stdin.

## Alternatives considered

- **Limit Bash through the prompt alone**: prose does not bind an agent that
  reads attacker-controlled text.
- **No Bash at all**: the agent could not read history.

## Consequences

- A new command the agent needs must be added to `ALLOWED_TOOLS`.
- Revisit if Claude Code changes how `dontAsk` resolves against user settings.
