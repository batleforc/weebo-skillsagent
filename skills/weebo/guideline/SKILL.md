---
name: weebo-guideline
description: House working rules for any Weebo project, whatever the language — how to behave, where weebo-good-practice says what Rust and TS code must look like. No comment nobody will re-read, fix the root cause and not the symptom, never bend a gate to get green, fail loud, one source of truth, a rule is checked and not remembered, keep the implementation's source (RFC, ADR, issue, debt ledger, todo.md) in step with the code, prove it works before saying done. Use at the start of any coding, debugging, refactoring or review task, when implementing from an RFC, issue, plan or todo list, before writing a comment, when a test, lint or hook fails, when about to add a guard, retry, fallback, default or `allow`, and before handing a change over.
---

# Weebo guideline

The rules every house skill repeats in its own words, said once. They are about how you work;
`weebo-good-practice` is about what the code looks like, `ponytail` about how much of it there is.
When a more specific skill disagrees with a line here, the specific skill wins.

## 1. Comments: only what will be re-read

A comment earns its place if someone reading it in six months learns something the code cannot
say. Everything else is noise that goes stale.

- **Never write**: a restatement of the code (`// increment the counter`), a narration of your
  change (`// added for the new flow`, `// fixed`, `// now uses X`: that is the commit message),
  a doc comment that repeats the signature, section banners, commented-out code, a `TODO` with no
  issue behind it.
- **Do write**, in one line: the why. A constraint from outside, a trade-off, the bug or spec that
  explains a strange line. Plus the house markers that are checked or searched: `// SAFETY:`,
  `reason = "…"`, `-- <why>` after a disabled rule, `shortcut: <the limit>, <when to upgrade>`.
- **A warning comment is a missing check.** `// do not change`, `// keep in sync with X`,
  `// must be called first`: make it a type, a test or a lint, then delete the comment.
- Same for names: rename the thing rather than explain a bad name.
- Leave the comments you did not write alone unless your change makes them false.

## 2. Bugs: fix where it went wrong, not where it showed

1. **Reproduce first.** No fix for a failure you have not seen fail. When stuck, read the real
   state (log, debugger, print) instead of guessing again.
2. **Ask why until the answer is a wrong decision in the code**, not "it was null here".
3. **Is the state that broke it legitimate?** Yes: handle it where the code broke. No: a check
   there hides the bug, so find what produced the state.
4. **Fix the pattern, not the instance**: grep the callers and the siblings with the same fault.
5. **Leave the test that would have caught it** (`weebo-testing`).

The usual ways to hide a bug, each a red flag in your own diff: a new `if x == null` guard, a
retry, a `sleep`, a swallowed error, a default value, a clamp, a bumped timeout, a special case
keyed on the failing input.

If the root cause is out of scope, land the smallest honest fix and say what is left open. Never
present a workaround as the fix.

## 3. Gates: fix the code, never the gate

A red test, lint, hook, audit or coverage threshold is information.

- Never `--no-verify`, never skip, delete or loosen a failing test, never lower a threshold, never
  downgrade a dependency to turn a gate green.
- An escape hatch is one line, on the smallest scope, with its reason, in the form the tool checks
  (`#[expect(…, reason)]`, `@ts-expect-error <why>`), so it dies with the code it excused. Never
  file-wide, never bare. Name each new one in the hand-over.
- **A gate that cannot fail is not a gate**, and a skip is never silent: say what did not run.
- **A rule you repeat twice becomes a check** (lint, type, test, hook, task). Rules are checked,
  not remembered.

## 4. Fail loud

- No ignored error, no empty `catch`, no silent fallback. An unknown key, a typo or a missing tool
  is an error, never a default.
- Validate once, at the trust boundary, into a type that cannot hold an invalid value; inside,
  trust the type.
- Everything that can grow has a limit and a timeout.

## 5. One source of truth

- A value lives in one place and is written by one task (the version, a workspace dependency, the
  OpenAPI spec). Everything else is generated from it: regenerate, never hand-edit the output.
- Vendored code is never edited: change it upstream or through the sync task.
- Commands live in the Taskfile; hooks and CI call the task, never a copy of its commands.
- Pin what is mutable (image digests, action SHAs), on the latest version without a CVE.

## 6. Scope and hand-over

- The smallest complete change (`ponytail`). No drive-by refactor, rename or reformat: report
  what you noticed instead of fixing it unasked.
- One concern per commit, so bisect and revert stay one step.
- **Prove it on the real thing** before saying done: run the feature, read the actual value,
  read the diff. "It compiles" and "the tests should pass" are not proof.
- Report faithfully: what ran, what failed with its output, what you skipped or could not check.
- Ask before anything that installs, publishes, deletes or cannot be undone.
- Keep the session sober: do not re-read what you already read, and hand brainless chores to
  `weebo-dum-e` rather than reasoning about them.

## 7. Keep the implementation's source in step with the code

Implementation work follows something: an RFC, an ADR, an issue and its checklist, the
`shortcut:` debt ledger, a `todo.md` or plan file. That document is a source of truth too: the
next person, or the next session, starts from it, not from your memory of this one.

- **Before starting**, find it and read it. Non-trivial work with no written source: say so, and
  propose one (`weebo-rfc`, `weebo-issue`) rather than working from chat alone.
- **Update it in the same change as the code**, never "later": tick the steps done, note what was
  dropped or deferred and why, move the RFC status (Accepted → Implemented), record new debt with
  its issue (`weebo-issue`), remove the `shortcut:` or `TODO` a change paid off.
- **When the code departs from the plan, change the plan in the same change**: amend the RFC,
  replace the ADR with a new one and delete the old (`weebo-adr`), rewrite the todo. A document that describes code that no longer
  exists is worse than none.
- A finished item is checked or removed, not left open; an empty `todo.md` is deleted.
- **Before saying done**, re-read the source: does it say what the code does now? Name what you
  updated in the hand-over.
