---
name: weebo-comment-hater
description: >
  Go through every code comment of a codebase or a section of it, sort each
  into tautology, stale, excuse, decision record or contract, then act: delete
  tautologies and stale comments, delete excuses and file an issue for the
  hack behind them, move decision records into ADRs and leave a link. Sets up
  a ratchet lint so the comment count can only go down, and estimates how many
  lines deleting all comments would shed. Repeatable: each run takes a batch
  and lowers the ratchet. Use for /weebo-comment-hater, "delete the comments",
  "nettoie les commentaires", "comment-hater", "ban comments in <dir>".
user-invocable: true
argument-hint: "[path to clean, default: whole repository] [--estimate: count and classify only, change nothing]"
---

# Comment hater

Most comments repeat the code, excuse it, or describe code that is gone. The
few that matter are decisions, and those belong where they can be found and
dated: an ADR. This skill is the repeatable process; run it again on the next
section.

## 1. Scope and estimate

Scope is the argument, default the repository. Always leave out: vendored and
generated code, lockfiles, `target/`, `node_modules/`, `graphify-out/`, and
anything a `vendor.toml` or `.gitattributes linguist-generated` marks.

Count before touching anything (install `tokei` through mise if missing,
after asking):

```bash
tokei <scope> --output json | jq '.Total.comments'
```

Check the number against the plain `tokei <scope>` table once: if the JSON
shape of the installed version differs, read the count from the table.

Report the estimate at the end as: comment lines now, lines that stay
(contracts, step 2), lines this run removed (`git diff --shortstat`), lines
still to go. With `--estimate`, classify a sample of 50 comments spread over
the scope, extrapolate the share per category, and stop.

## 2. Classify every comment

Read the code around each comment, not the comment alone.

| Category | It is one when | Action |
| --- | --- | --- |
| **Tautology** | it says what the next line visibly does (`// increment i`, `/** Gets the name. */` on `getName`) | delete |
| **Stale** | it names code, behaviour, a ticket or a person that is no longer there, or contradicts the code; commented-out code | delete |
| **Excuse** | it admits the code is a hack and lets it stay: `TODO`, `FIXME`, `HACK`, `XXX`, "temporary", "for now", "should be", "not ideal", "workaround" | delete, and file an issue for the hack |
| **Decision record** | it explains a non-obvious choice a reader would otherwise undo: why this algorithm, this order, this limit, this dependency | move to an ADR, replace with a link |
| **Contract** | a tool or a consumer reads it | **keep** |

Contracts, never deleted by this skill:

- doc comments that produce published documentation: rustdoc on public
  items, comments Utoipa turns into the OpenAPI description, JSDoc/TSDoc on
  exported API, docstrings;
- directives: `// SAFETY:` on `unsafe`, `eslint-disable`, `@ts-expect-error`,
  `biome-ignore`, `# noqa`, `# shellcheck`, `//go:build`, `# syntax=`,
  shebangs, editor and coverage pragmas;
- licence and SPDX headers;
- comments in configuration formats with no other way to explain a value
  (TOML, YAML, Taskfile, Containerfile): judge these as decision records only
  when they are long.

A doc comment that is a tautology is still a tautology: delete the text, keep
the item documented only if the published doc needs it.

Unsure between tautology and decision record: ask what a reader loses without
it. Nothing → tautology. A reason → decision record.

## 3. Act

Work in batches a reviewer can read: one directory or module per MR, about
300 comments at most. Not everything goes in one MR; the ratchet (step 4)
holds the ground between runs.

- **Tautology / stale**: delete. If deleting makes the code unclear, the fix
  is a better name or a small extraction, not the comment back.
- **Excuse**: collect them all, then call `weebo-issue` once for the batch
  (one issue per hack, one question to the user). Delete the comment once its
  issue exists. Where the project keeps a `shortcut:` debt ledger (ponytail),
  keep the marker and reduce it to the reference: `shortcut: #123`. If the
  user skips the issue, leave that comment in place and list it in the report.
- **Decision record**: write the ADR with `weebo-adr` (without it:
  `docs/adr/NNNN-<kebab-title>.md` with Context, Decision, Alternatives,
  Consequences), dated from the commit the comment came from (`git blame`).
  Several comments about one decision make one ADR. Replace the comment with
  a single line: `ADR-NNNN: <title>`.

Then run the project's checks (`task lint`, `task test`): deleting a
directive by mistake shows up here. Regenerate API docs if doc comments moved.

## 4. Ratchet lint

The rule: in a ratcheted scope, the number of comment lines never goes up.
Contracts and ADR links are counted too, so the number does not reach zero;
it only has to never grow.

`.comment-ratchet`, one scope per line, committed:

```
crates/wska/src 412
ui/src 96
```

`.tasks/lint.yaml` (or the project's lint taskfile), wired into `task lint`
and so into the pre-commit hook and CI:

```yaml
  comments:
    desc: "Comment ratchet: fail when a scope listed in .comment-ratchet has more comment lines than its recorded maximum"
    cmds:
      - |
        set -eu
        fail=0
        while read -r scope max; do
          [ -n "$scope" ] || continue
          n=$(tokei "$scope" --output json | jq '.Total.comments')
          if [ "$n" -gt "$max" ]; then
            echo "$scope: $n comment lines, maximum $max. Delete the new comments, or record the decision in an ADR."
            fail=1
          elif [ "$n" -lt "$max" ]; then
            echo "$scope: $n comment lines, below $max. Lower it in .comment-ratchet."
          fi
        done < .comment-ratchet
        exit "$fail"
```

- First run on a scope: add its line with the count **after** this run's
  deletions.
- Every later run: lower the number to the new count. Never raise it; a new
  contract comment is paid for by deleting another comment in the same scope.
- Add `tokei` and `jq` to `mise.toml`.

## 5. Report

- Counts per category, and what was done with each.
- Issues created (links), ADRs written (paths).
- Comments left in place and why (skipped issues, unsure cases).
- The estimate from step 1: lines shed by this run, lines still to shed in
  the scope and in the whole repository.
- The next scope to run on.

Commit preparation: `weebo-commit` (one commit for deletions, one for the
ADRs, one for the ratchet).
