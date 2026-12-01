---
name: weebo-adr
description: >
  Write, replace or list Architecture Decision Records in `docs/adr/`: one
  short numbered Markdown file per decision in force, giving only the "why"
  (context, alternatives, consequences) since the code is the reference for
  what the application does. A changed decision gets a new ADR that absorbs
  the old one as an alternative, and the old file is deleted: no status, no
  history in the tree. Short `ADR-NNNN` references link the code to it. Use
  when a non-obvious technical choice is made or found (a library, a pattern,
  a limit, a trade-off), when a code comment explains "why" at length, when
  code departs from an ADR it cites, when asked for an ADR, "note cette
  décision", "pourquoi on a choisi X", or /weebo-adr. For a change still to
  be argued, use weebo-rfc instead.
user-invocable: true
argument-hint: "[new <title> | replace <NNNN> <title> | list]"
---

# Architecture Decision Records

An ADR records **one decision that is in force**, and why, so nobody undoes
it by accident or argues it again without the context. It is short: a page a
newcomer reads in two minutes.

The code is the reference for **what** the application does; the ADR only
adds the **why**. `docs/adr/` holds the decisions in force and nothing else:
two sources of truth, and an agent no longer knows which one to trust. A
decision that changed is not kept beside its replacement; git keeps it.

## 1. ADR, RFC, or nothing

| Situation | Write |
| --- | --- |
| The choice is made (now, or long ago and only a comment or a memory says why) | an **ADR** |
| The change is still to be argued, has security or operability impact, or needs sign-off | an **RFC** (`weebo-rfc`); when it is accepted, each lasting decision in it may get an ADR that links back |
| The choice is obvious from the code, local to one function, or cheap to reverse | nothing |

The test: would a competent newcomer be tempted to change this, and be wrong?
Then it needs an ADR, unless a better name, a type or an extraction makes the
code say it on its own: do that instead, and keep ADRs for what the code
cannot express (a constraint from outside, a trade-off, a rejected
alternative).

## 2. Where and how they are named

- Directory: the project's existing one if it has ADRs (`docs/adr/`,
  `docs/decisions/`, `doc/adr/`); otherwise `docs/adr/`.
- File: `NNNN-<kebab-case-title>.md`, four digits, next free number, never
  reused. The title names the decision, not the problem:
  `0007-store-sessions-in-postgres.md`, not `0007-session-storage.md`.
- Numbers are never reused, even once their file is deleted: an old
  `ADR-NNNN` in git history or an MR must not point to a different decision.
- `docs/adr/README.md` is the index: one row per ADR in force (number, title,
  date). Update it in the same change.

## 3. The file

```markdown
# ADR-NNNN: <the decision, as a sentence>

- Date: YYYY-MM-DD
- Deciders: <who decided>
- Replaces: — | ADR-MMMM (deleted, see git history)
- Related: <RFC, issue or MR links>

## Context

<The situation and the forces at play: constraints, numbers, what hurt.
Facts a reader can check, not the solution.>

## Decision

<The rule, in one to three present-tense sentences, precise enough to tell
whether code follows it. Do not describe the implementation: the code does.>

## Alternatives considered

- **<alternative>**: <why not, in one or two sentences>
- **<the replaced decision, if any>**: <what it was, why it held then, why it
  no longer does>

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

## 4. No status: replace, then delete

An ADR in `docs/adr/` is in force; there is no status line. `Proposed` is an
RFC (`weebo-rfc`); a decision dropped with nothing in its place is deleted
along with the code references to it.

An ADR is not edited, except to fix a typo or a stale path. When the code
departs from a decision it cites, or the decision changes:

1. write a new ADR with `Replaces: ADR-MMMM`; its Context says what changed,
   and the old approach goes into **Alternatives considered** with why it
   held then and why it no longer does;
2. delete the old file (`git rm`) and its index row;
3. point every code reference at the new number.

All three in the same change: an index, a file and the code that disagree
are the two sources of truth this rule exists to prevent.

## 5. Link the code to it

Where the code only makes sense with the decision, leave a one-line
reference and nothing else:

```rust
// ADR-0007: sessions live in Postgres
```

The reference is the only "why" comment that stays; the reasoning lives in
the ADR (`weebo-comment-hater` moves long ones there). A reference whose
file is gone, or whose code no longer follows the ADR, is drift: fix it with
§4, never by editing the ADR to match.

## 6. After writing

- Show the ADR to the user before it is committed: it is signed with their
  name as decider.
- If work remains to apply the decision everywhere, propose the issue with
  `weebo-issue`.
- Commit it with the change that implements it, or alone as
  `docs(adr): record ADR-NNNN <title>` (`weebo-commit`). An ADR whose
  decision is the user's carries no co-author trailer.

`list`: print the index, and flag any file missing from it, any row with no
file, any number used twice, and any `ADR-NNNN` reference in the code whose
file does not exist (`grep -rnoE 'ADR-[0-9]{4}'`, excluding `docs/adr/` and
generated code).
