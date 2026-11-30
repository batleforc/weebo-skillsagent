---
name: weebo-code-grading
description: >
  Grade a change (MR, branch, commit range) or a directory from A to E on six
  weighted axes (correctness, tests, security, simplicity, robustness, docs),
  every lost point backed by a file:line or a command output, with caps for
  critical findings. The grade is computed from measured checks and the
  findings of a review, so the same input gives the same grade. Use for
  "grade this code", "note ce code", "quelle note pour cette MR", "compare
  these two implementations", /weebo-code-grading. Not a review: it measures,
  `weebo-mr-review` finds what to fix.
user-invocable: true
argument-hint: "[MR/PR number, branch, commit range or path; default: current branch against its target]"
---

# Code grading

A review lists what to fix. A grade is a number you can compare: this MR
against the last one, two implementations of the same thing, a module over
time. It is only worth something if it is repeatable, so nothing here is
scored on impression.

## 1. Scope

- **A change** (default): grade what the diff adds or modifies. Debt that
  was already there is not charged to the change.
- **A directory**: grade its current state; say so in the report, the two
  kinds of grade are not comparable.

## 2. Collect the evidence

Run what exists; a missing tool leaves its axis "not assessed", it does not
score zero.

| Evidence | From |
| --- | --- |
| Findings with label, file:line and scenario | `weebo-mr-review` on the same scope. Reuse a review made in this session; otherwise run it (without posting) |
| Tests pass, coverage of the changed lines | `task test`, the project's coverage task (`weebo-testing`) |
| Vulnerabilities | `task audit` (`weebo-security`) |
| Lint | `task lint` |
| Size | `git diff --shortstat <target>...HEAD`, generated files excluded |

## 3. Score each axis

Each axis starts at 100 and loses points only for evidence.

| Axis | Weight | Loses points for |
| --- | --- | --- |
| Correctness | 30 | `blocker` −40, `issue` −15, each on correctness |
| Tests | 20 | failing test −100; changed-line coverage under the project's gate (80% by default): −2 per point missing; new logic with no test −20 each; a test deleted or loosened to pass −30 |
| Security | 15 | critical or high vulnerability or security `blocker` −100; medium −30; security `issue` −15 |
| Simplicity | 15 | simplicity finding −10 each; change over 400 lines not split −10; dead or duplicated code added −10 each |
| Robustness | 10 | unchecked failure added (`unwrap`, `expect`, ignored `Result`, `any`, `!`, swallowed exception) without a stated reason −10 each; lint error −10 each |
| Docs | 10 | behaviour changed without its doc, changelog or API spec −25 each |

An axis never goes below 0. `suggestion`, `question` and `praise` cost and
earn nothing.

## 4. Compute the grade

```
score = Σ(axis score × weight) / Σ(weight of the assessed axes)
```

| Score | Grade |
| --- | --- |
| ≥ 90 | A |
| ≥ 75 | B |
| ≥ 60 | C |
| ≥ 40 | D |
| < 40 | E |

Caps, applied after the computation:

- A failing test, a critical or high vulnerability, or a secret in the diff →
  no better than **D**.
- Any open `blocker` → no better than **C**.
- Fewer than four axes assessed → no grade: report "not gradable" and what is
  missing.

## 5. Rules

- **No evidence, no points lost.** Every deduction cites a `file:line` or the
  command and its output line. A deduction you cannot cite is removed.
- **Not assessed is not zero.** The axis leaves the computation and the
  report names it.
- **Same weights every time.** Do not adjust weights or thresholds for one
  change. A project that wants its own writes them in its `CLAUDE.md`; quote
  them in the report.
- **Do not grade to please.** The grade follows the table, including when the
  code is yours.

## 6. Report

```markdown
## Grade: B (78/100) — change `feat/issue-proposal` against `main`

| Axis | Score | Weight | Evidence |
| --- | --- | --- | --- |
| Correctness | 85 | 30 | issue: src/x.rs:42 empty list → panic |
| Tests | 60 | 20 | changed-line coverage 70% (gate 80%) |
| Security | 100 | 15 | task audit: 0 findings |
| Simplicity | 90 | 15 | duplicated helper src/y.rs:10 |
| Robustness | 100 | 10 | — |
| Docs | not assessed | 10 | no docs in this project |

Caps applied: none.

### Cheapest points
1. Cover src/x.rs:40-55 → Tests +20 (≈ +4 overall)
2. …
```

End with the three actions that win the most points, in order. When two
implementations are compared, give one table per implementation and the
difference per axis; do not pick a winner on the total alone when a cap
applied to one of them.
