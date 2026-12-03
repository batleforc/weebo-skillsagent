---
name: weebo-rfc
description: >
  Write, revise or land an RFC (design document) in the BatleHub house style,
  with mandatory security, supply-chain, privacy and operability blocks and
  mocks of every visible change. Use when the user asks for an RFC or design doc, a "bis" of an existing RFC, to
  resolve an RFC's open questions, to threat-model a proposed change, to move
  an RFC to In review / Accepted / Implemented / Rejected, or to check one is
  ready for sign-off, or for a last multi-agent review ("last review").
  Not for bug fixes, changelog entries or a roadmap alone.
user-invocable: true
argument-hint: "[new|revise|land|review|last-review] [title or NNNN]"
---

An RFC is a change worth arguing about *before* it is written, and the document
is what the argument is had against. The form lives in two files beside this
one, pointed at rather than repeated, because a third copy would drift:

- `template.md` — sections, header table, status vocabulary, what to delete.
  Read it in full before `new`.
- `concerns.md` — the questions behind the mandatory blocks (§7 to §11), and
  the table saying which ones need full treatment for which kind of change.
- `personas.md` — an example persona catalogue, written for BatleHub, to copy
  to `docs/personas.md` when the repo has none (see §2.P).

If the repo has its own template (`docs/internal/0000-rfc-template.md`) and
`task rfc:*` tasks, as batlehub/batlehub does, use those for the mechanics and
this skill for the rules; where the repo template lacks §8 to §11 of ours, add
them.

In this file `§N` always means a section of the RFC, never of this file. RFC
section numbers are fixed (see `new`), so `§7` is Security in every RFC.

## Before writing a line

**Verify against the source, not memory or the roadmap.** A roadmap entry is a
hypothesis written without the code open; BatleHub's RFC 0024 found two of its
claims wrong within the hour.

- Read the code the change touches and quote it: file, function, line. For a
  protocol, read the real client's source and name its version.
- Probe the real thing (`curl -sI`, a `HEAD` on the real files) for sizes,
  types, status codes, redirects. Numbers come from probes, not estimates.
- Read the nearest sibling RFC and reuse its vocabulary.
- Read the repo's persona catalogue (`docs/personas.md` or wherever the docs
  keep it) and pick who the change touches; §2.P is written from it.
- Grep for every type, function and file the RFC names. Inventing symbols the
  codebase does not have makes it hard to review and harder to build.
- **Map the attack surface before designing**: list the inputs that become
  attacker-controlled, the boundaries crossed, and the data that moves. The
  design is then written to that map, not the map retrofitted to the design.
- Run `task audit` (or the stack's audit) before proposing a dependency, and
  read its advisories, licence and maintenance health.
- **Note each source as you read it**, pinned (commit SHA, version, probe
  command and date, URL and date read): it becomes an entry of §17 *References
  and sources*. Reconstructing them afterwards is how a memory gets cited as a
  fact.

## `new` — scaffold, fill, check

- Number: one past the highest that ever existed in `docs/rfc/`, zero-padded to
  4, never reused. `task rfc:new TITLE=… SETTLES=…` when the repo has it,
  otherwise copy `template.md` to `docs/rfc/NNNN-<slug>.md` by hand and add it
  to whatever index the docs keep.
- Fill top to bottom, **delete every HTML comment**. Section numbers are
  fixed: a section or subsection that does not apply keeps its heading and one
  sentence on why, never a bare "N/A" and never deleted. Only §18 waits for
  `land`.
- `Co-author` is the model that wrote it with the user. `Touches` lists the
  components and trees actually edited. `Risk` is the highest rating among
  §7 to §10.

## What no gate checks

- **Motivations are numbered and falsifiable**, each naming the code path or
  workflow that hurts today.
- **Non-goals are the most useful section.** What a reasonable reader would
  assume is in scope, one clause each on why not.
- **Before / after shows, prose tells, and it is drawn**: a config or client
  snippet and a mermaid diagram of the two paths, marking the request that is
  refused, rewritten or newly trusted.
- **Behaviour rules state the uninteresting case**: nothing blocked, the
  default upstream, an option absent as distinct from empty.
- **Validation splits hard errors from warnings**, and says where the operator
  sees each warning. A log line nobody reads is not an answer.
- **The design names the invariant**: "because X, Y cannot happen here".
- **Every security claim names its enforcement**: the function that checks it
  and the test that proves the bypass is refused. "Only admins can do this" is
  a claim; "`require_admin` in `routes/policy.rs` gates it, and
  `policy_denies_reader` proves it" is a design.
- **Defaults are safe**: a new option defaults to the closed, private, off
  side; a default that is not the safe one says why in §4.1.
- **Security controls fail closed** unless §10.2 argues otherwise, explicitly.
- **A "deliberately untouched" list** for what a reviewer will go looking for.
- **Alternatives are rejected on a concrete cost.** The literal reading of the
  roadmap entry is usually one of them; "do nothing" often is too.
- **Decisions keep their numbers**: moved from *Still open* to *Resolved* with
  the decision in bold and a one-line rationale. If it went against the draft's
  recommendation, say so.
- **Phases each leave the tree green**, and a security control never lands in a
  later phase than the surface it protects.
- **Every borrowed fact is cited**: a quoted line of code, a probe's number, a
  spec's rule, a client's behaviour, a CVE carries `[Rn]` pointing into §17,
  where the source is pinned. A claim with no entry reads as the author's own
  reasoning; uncited entries are deleted.
- **Word count**: past ~4 000 words, mark it as reference material the way the
  repo's docs do. Prose wraps at 80 columns; tables and code are exempt.

## The mandatory blocks

Five blocks exist in **every** RFC, including a *bis*:

| Block | Holds |
| --- | --- |
| §6.P Proof against a real client | numbered observations a real consumer will produce |
| §7 Security | rating, threat model with STRIDE rows, authn/z, input, secrets, abuse |
| §8 Supply chain | every new dependency, image, action or tool, with CVE and licence status |
| §9 Data and privacy | every new datum: personal or not, where, how long, who reads it |
| §10 Operability | metrics, audit trail, alerts, failure direction, capacity |

§11 (accessibility, i18n, compliance, licensing, docs) is always present too,
one line per concern, each either handled or ruled out with its reason.

**An RFC missing any of them is not valid.** It stays `Draft`, is not signed
off, and `land` has nothing to measure against. "This change has no security
dimension" (or no new dependency, no new data, no client surface) is a valid
answer **inside** the block, with its reason — never a reason to delete it. The
two are indistinguishable afterwards: a missing block does not say whether the
author decided nothing applied or never asked. The written answer is a claim a
reviewer can refuse; that is why it is written.

**Size each block to the change.** The table in `concerns.md` says which blocks
get full treatment for this kind of change; every other block is one sentence,
not the template's tables filled with "n/a" rows. That sentence is the whole
block:

```markdown
## 8. Supply chain

No new dependency, image, action or tool: the retry reuses `tokio::time`,
already in `Cargo.lock`, and `task audit` is unchanged.
```

Distrust your own judgement on a change that *feels* harmless. A log line can
leak a token, a metric label can carry an email, a "read-only" endpoint can
enumerate tenants, and a docs change can publish an internal hostname.

### §6.P, the proof

Name the real consumer — package manager, browser, CLI, operator workflow — its
pinned version, and numbered **observations**, not intentions: the command run,
what crossed the wire, the fact that settles it (exit code, the client's own
error text quoted, a request that was *not* made, a counter that moved). The
floor includes one success and one **refusal**: what must be denied, denied,
with proof the refused bytes were never fetched. One observation reads like:

> 3. `cargo 1.83 fetch` with a token lacking `read` on `foo` exits 101 with
>    `failed to get foo … 403 Forbidden`; the proxy log shows no upstream
>    `GET` for `foo`, so the refused bytes were never fetched.

In BatleHub, map the change to
its heavy suite (`tests/heavy/authz.sh` for grants and tokens, `airgap.sh`,
`quarantine.sh`, `soak.sh`, …).

When no client can observe the change, keep the heading and write three
sentences: what a client would have seen had it a surface, why it has none, and
which suite carries the regression signal instead.

### §7, security

Start with the rating. Draw the trust boundaries (mermaid), then one STRIDE row
per real threat with its mitigation, the code that enforces it and the residual
risk with who accepted it. §14 then carries **one negative test per row**: the
bypass attempted, refused. New parsers get a fuzz target; how each test layer is
written and run is the `weebo-testing` skill.

### §2.P, personas and journeys

Who uses, operates or integrates with what changes, in what context, how, and
along which path. An RFC adding a registry to BatleHub lists the developer
pulling through `cargo`, the CI runner publishing with a token, the operator
declaring the upstream in Helm and the admin granting access, each with the
journey from their starting point to the outcome. Without it a reviewer argues
about a mechanism with no idea who walks through it.

- **Eligible** whenever a person or a machine (CI, mirror, another service)
  uses, operates or integrates with what changes. Not a mandatory block: when
  nobody's journey changes, as in an internal refactor, §2.P is one sentence
  saying so and why.
- **Personas come from the repo's catalogue**, named, not redescribed. A
  persona the catalogue lacks is added to it in the same change, and its row
  says "new". With no catalogue yet, the RFC creates `docs/personas.md` from
  `personas.md` beside this file, keeping only the personas the repo has.
- **The table** gives each persona its context (where it works, with what
  constraints), what it uses the change for, how (the client, version and
  surface), and how often.
- **One journey per persona**, drawn as a mermaid `flowchart LR` from the
  starting point to the outcome, the step the RFC adds, changes or refuses
  marked. A sentence under it says why that persona cares.
- **The rest of the RFC follows the journeys**: §4.5 mocks the screens met on
  them, naming the persona; §6.P proves at least one journey per persona,
  refusal included; §7.1 takes its actors from the table and adds the hostile
  ones.

## Diagrams

Two to four mermaid diagrams in §5 beside the before/after and the trust
boundaries. `flowchart` for a decision, `sequenceDiagram` for a request
crossing components, `graph` for wiring; each with a sentence saying what it
proves. Wrap labels in double quotes, `<br/>` for line breaks, and inside a
label use `#91;` `#93;` `#123;` `#125;` for brackets and braces — but the braces
that make a decision node (`B{"blocked?"}`) are structure, not label. Run the
repo's mermaid check if it has one; a broken fence can build green and render an
error box.

### §4.5, mocks

When the change alters anything a person sees — web UI, TUI, CLI output,
prompts, help or error text — §4.5 carries a mock of each touched screen or
command; a reviewer argues about wording and layout before they are built, not
after. Not a mandatory block: with no visible surface, §4.5 is one sentence
saying so and why.

- **Every state, not just the happy one**: nominal, empty, error with the real
  message text, and the §6.P refusal as the user sees it.
- **CLI and TUI are drawn as exact output** in a `text` fence: the command, the
  columns, the colours named (`[red]`), the exit code. Box-drawing for TUI.
- **Web UI**: an ASCII wireframe in a `text` fence for layout; when look
  matters, an HTML mock at `docs/rfc/assets/NNNN-<screen>.html` built with the
  `batlehub-design` skill (its tokens and components, nothing invented), linked
  from §4.5. Without that skill installed, the wireframe alone.
- One sentence under each mock: what it decides. §11 accessibility then
  refers to the mocks (focus order, contrast, what a screen reader announces).

## What else changes with an RFC

| When | What |
| --- | --- |
| Any header edit | the RFC index / sidebar (generated where the repo generates it) |
| It covers a roadmap entry | the entry gains `(RFC NNNN, path, status)` and moves with it |
| It corrects a claim elsewhere | that page, in the same change |
| It names a persona the catalogue lacks | `docs/personas.md`, in the same change |
| It adds a repo convention | `CLAUDE.md` (one paragraph) and the contributing docs |
| It adds a dependency | `task audit` stays green; licence policy updated |
| It adds an API | the generated spec (utoipa) and the generated client (HeyApi) |

## `review` — is it ready?

Read it as the reviewer would, and report in this order:

1. Each mandatory block (§6.P, §7, §8, §9, §10): present with content, present
   with a reasoned "none", or **missing**. Any missing → not valid, say so first.
2. Security claims without an enforcement point or a negative test.
3. Defaults that are not the safe side, and controls that fail open, without
   their argument.
4. A visible surface changed without a §4.5 mock, or mocks missing the error
   and empty states.
5. A change someone uses or operates without §2.P, a persona missing from the
   catalogue, or a persona whose journey no §6.P observation walks.
6. Questions still open.
7. Claims presented as verified with no §17 entry, and entries pinned to a
   branch, a "latest" or no date.
8. Everything else from §3 that is weak.

## `revise` — questions and status

- Resolve a question by moving it up with its number and the decision; never
  delete it.
- **No move to `In review` while a mandatory block is missing**: the review
  argues against the blocks, so they come first. Open questions may remain;
  settling them is what the review is for.
- **No move to `Accepted` while *Still open* is non-empty** or a `blocker`
  stands. A question reopened by review keeps the RFC `In review`; it does not
  send it back to `Draft`.
- Vocabulary: `Draft`, `In review`, `Accepted`, `Implemented`, `Rejected`,
  `Superseded by NNNN`. Files never move or get renumbered.
- Reopening a settled RFC is a *bis*, not an edit beyond a pointer in its
  header.
- A security finding raised in review that changes the design is a resolved
  question with its number, not a silent edit to §7.

## `land` — when the implementation ships

- Append `## 18. Revision against the tree (YYYY-MM-DD)`: what shipped and every
  point where it differs from the text, each with its reason; a §2.P journey
  that shipped differently is one of those points. Do not rewrite the earlier
  sections; the delta is the record.
- Say what the proof observed, not what the RFC predicted. Sources it relied
  on (the commits that shipped, the client version actually run) join §17.
- For each §7 threat row: the test that now proves it, or the row that turned
  out not to hold and what replaced it. For §8: the versions that actually
  shipped and `task audit`'s result. For §4.5: each mock against what shipped
  (a screenshot or the real output), differences listed; the mocks stay as
  written.
- Status `Implemented` with the landing dates; `Touches` and `Risk` updated;
  roadmap ticked; the index regenerated.

## `last-review` — the review panel

Only when the user asks for it ("last review", "final review", `last-review`):
six subagents cost too much to run on every pass. Run the `review` checklist
first and fix what it finds; the panel reads what is left. The
author is the worst reader of their own document, so six reviewers read it cold,
each through one lens. Launch them **in parallel, in one message**, as read-only
subagents. Give each the RFC path, the repo root, its lens below, and the repo's
code-navigation rules (graphify, …) — never your own opinion of the RFC, or it
comes back confirmed.

| # | Lens | Reads first | Asks |
| --- | --- | --- | --- |
| 1 | User experience | §1, §2.P, §4 (mocks in §4.5), §11, §13 | Is a persona missing, or a journey that skips a step it really takes? Can the user or operator guess the config, read the errors, find the warnings, migrate without help? Is the uninteresting case stated? Does every visible change have a mock, in every state, that matches the text? Keyboard, contrast, every locale for UI? |
| 2 | Security | §5, §7, §8, §9 | Try to break it: an input missing from the attack-surface map, a STRIDE row without enforcement or negative test, a default on the open side, a control that fails open, a secret or personal datum in a log, label or error. |
| 3 | Resilience | §10.2, §10.3, §6 | Each new dependency down, slow or lying: what happens, which direction it fails, timeouts, retries without storms, idempotency, restart mid-operation, HA, backup and restore of the new state. |
| 4 | Code quality | §5, §6, §14, §16 | Every named symbol exists (grep it); the design fits the codebase's layers and idioms; the invariant is real; no needless abstraction or dependency; the test plan proves the claims; each phase leaves the tree green. |
| 5 | Stability | §4.1, §10, §13, §14 | What that works today could this break: compatibility, defaults that change, migrations and their rollback, existing suites that must stay green, behaviour under soak and load, deprecation path. |
| 6 | Honesty and completeness | the whole RFC | Does it solve each numbered motivation? Claims stated as verified that were assumed, or with no pinned §17 entry; numbers without a probe; strawman alternatives; risks or questions buried instead of in §15; any mandatory block missing or answered "none" without a reason; leftover template comments. |

Each reviewer verifies against the code, not only the text, and returns a list
of findings: severity (`blocker`, `major`, `minor`), the RFC section, the
problem, the evidence (RFC quote or `file:line`), and the fix. "Nothing found"
is a valid answer only with what was checked.

Then triage, yourself:

1. Merge duplicates across lenses; keep the strongest evidence.
2. Re-check every `blocker` and `major` against the RFC and the code. Drop what
   does not hold, and say so — a reviewer's confidence is not evidence.
3. A finding that changes the design becomes a numbered question in §15
   *Still open* (see `revise` above). A fix that changes no decision — a missing
   reason, a wrong symbol, an unstated default — is made in the text.
4. Any `blocker` left → the RFC cannot move to `Accepted`.

## Finish

Run the repo's docs gates if it has them and report the last line. Then tell the
user, in this order: the number and path; the state of each mandatory block
(cases, reasoned none, or missing — missing first and loudly); the security
rating and the highest residual risk; what is still open; if it ran, the panel's
verdict per lens (blockers first, then what was fixed, moved to §15 or dropped,
and why); every other file touched; what was verified against real code or a
real client versus assumed. Do not commit: the user signs.

---

Derived from `.claude/skills/rfc` and `docs/internal/0000-rfc-template.md` in
[batlehub/batlehub](https://github.com/batlehub/batlehub) at `2336695`
(Apache-2.0), extended with the security, supply-chain, privacy and operability
blocks.
