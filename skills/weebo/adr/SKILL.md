---
name: weebo-adr
description: >
  Write, supersede or list Architecture Decision Records in `docs/adr/`: one
  short numbered Markdown file per decision already taken (context, decision,
  alternatives, consequences), never edited afterwards, only superseded, with
  an index and a short `ADR-NNNN` reference from the code it governs. Use when
  a non-obvious technical choice is made or found (a library, a pattern, a
  limit, a trade-off), when a code comment explains "why" at length, when
  asked for an ADR, "note cette décision", "pourquoi on a choisi X", to
  supersede an earlier decision, or /weebo-adr. For a change still to be
  argued, use weebo-rfc instead.
user-invocable: true
argument-hint: "[new <title> | supersede <NNNN> <title> | list]"
---

# Architecture Decision Records

An ADR records **one decision that has been taken**, and why, so nobody undoes
it by accident or argues it again without the context. It is short: a page a
newcomer reads in two minutes.

## 1. ADR, RFC, or nothing

| Situation | Write |
| --- | --- |
| The choice is made (now, or long ago and only a comment or a memory says why) | an **ADR** |
| The change is still to be argued, has security or operability impact, or needs sign-off | an **RFC** (`weebo-rfc`); when it is accepted, each lasting decision in it may get an ADR that links back |
| The choice is obvious from the code, local to one function, or cheap to reverse | nothing |

The test: would a competent newcomer be tempted to change this, and be wrong?
Then it needs an ADR.

## 2. Where and how they are named

- Directory: the project's existing one if it has ADRs (`docs/adr/`,
  `docs/decisions/`, `doc/adr/`); otherwise `docs/adr/`.
- File: `NNNN-<kebab-case-title>.md`, four digits, next free number, never
  reused. The title names the decision, not the problem:
  `0007-store-sessions-in-postgres.md`, not `0007-session-storage.md`.
- `docs/adr/README.md` is the index: one row per ADR (number, title, status,
  date). Update it in the same change.

## 3. The file

```markdown
# ADR-NNNN: <the decision, as a sentence>

- Status: Accepted
- Date: YYYY-MM-DD
- Deciders: <who decided>
- Supersedes: — | ADR-MMMM
- Superseded by: —
- Related: <RFC, issue or MR links>

## Context

<The situation and the forces at play: constraints, numbers, what hurt.
Facts a reader can check, not the solution.>

## Decision

<What we do, in the present tense, precise enough to tell whether code
follows it.>

## Alternatives considered

- **<alternative>**: <why not, in one or two sentences>

## Consequences

<What becomes easier, what becomes harder, what we now have to maintain,
and what would make us revisit this.>
```

Rules for the content:

- One decision per ADR. Two decisions that can change separately are two ADRs.
- Write the alternatives that were really considered; do not invent a strawman.
- Say what would make the decision wrong ("revisit if the dataset passes
  10 GB"): that is what the next reader needs most.
- A decision recovered from old code: date it from `git blame` / `git log` of
  the lines it governs, name the commit in Related, and say in Context that
  it was recorded after the fact. Do not invent a rationale: ask the user,
  and write "reason not recorded" for what nobody knows.
- No secrets, hostnames or customer names: ADRs are read as widely as the code.

## 4. Status, and never rewriting history

Statuses: `Proposed` (rare: prefer an RFC), `Accepted`, `Deprecated`,
`Superseded by ADR-NNNN`.

An accepted ADR is not edited, except to fix a typo or to change its status.
When the decision changes:

1. write a new ADR with `Supersedes: ADR-MMMM`, whose Context says what
   changed since;
2. set the old one to `Superseded by ADR-NNNN` (status line and index only);
3. update the code references.

## 5. Link the code to it

Where the code only makes sense with the decision, leave a one-line
reference and nothing else:

```rust
// ADR-0007: sessions live in Postgres
```

The reference is the only "why" comment that stays; the reasoning lives in
the ADR (`weebo-comment-hater` moves long ones there).

## 6. After writing

- Show the ADR to the user before it is committed: it is signed with their
  name as decider.
- If work remains to apply the decision everywhere, propose the issue with
  `weebo-issue`.
- Commit it with the change that implements it, or alone as
  `docs(adr): record ADR-NNNN <title>` (`weebo-commit`). An ADR whose
  decision is the user's carries no co-author trailer.

`list`: print the index, flag any file missing from it, any number used
twice, and any `Superseded by` that points nowhere.
