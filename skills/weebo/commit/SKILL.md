---
name: weebo-commit
description: >
  What to do before a commit in a Weebo project: one logical change per commit,
  check what is really staged, run the hooks' checks (`task recu`, `task lint`,
  gitleaks) before the user does, write the Conventional Commits message to a
  file with the command that validates it (the agent never commits: commits
  are signed by the user), and decide whether Claude is a co-author. Use
  before any commit, when asked for a commit message, "prépare le commit",
  "que faire avant de commit", or when unsure whether to add a
  `Co-Authored-By` trailer.
---

# Before a commit

The user signs and signs off every commit. You prepare it; you never run
`git commit`, `git commit --amend`, `git rebase` or `git push`.

## 1. One commit, one change

- A commit holds one logical change that builds and passes its tests alone.
  A refactor and the behaviour change it enables are two commits.
- Generated files (lockfiles, generated clients, `graphify-out/`, the docs
  catalogue) go in the commit of the change that regenerated them.
- If the working tree mixes several changes, list the split (files or hunks
  per commit, in order) and let the user stage it.

## 2. Look at what is staged

```bash
git status --short
git diff --cached --stat
git diff --cached            # read it: this is the commit, not what you remember writing
```

Stop and tell the user if the staged diff contains: a secret or token, a
`.env`, a debug print or a commented-out block, a file unrelated to the
message, a `target/` or `node_modules/` path, or a conflict marker.

The pre-commit hook may re-stage files (formatters, `task recu` output). Say
so when it will, so a partial `git add -p` is not silently widened.

## 3. Run what the hooks will run

Read the project's hooks (`cog.toml` `[git_hooks]`, `.hooks/`, `lefthook.yml`,
`.pre-commit-config.yaml`) and run the same commands first, so the user's
commit does not bounce:

```bash
task recu        # regenerate what must be regenerated
task lint
task test        # when the change touches code a test covers
```

A red check is fixed, never skipped. Do not propose `--no-verify`.

## 4. The message

Conventional Commits, checked by cocogitto:

```
<type>(<scope>): <what changed, imperative, lower case, no final dot>

<why, and what a reader cannot see in the diff; wrap at 72>

<trailers>
```

- Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`,
  `chore`, `revert`; the project's `cog.toml` may add or restrict them.
- Breaking change: `!` after the type or scope and a `BREAKING CHANGE:` trailer.
- Reference the issue the change closes (`Closes #12`) when there is one.
- The subject says what the change does for its user, not which files moved.

Write it to a file outside the index and give the user both commands:

```bash
cog verify --file .git/COMMIT_MSG_DRAFT
git commit -S -s -F .git/COMMIT_MSG_DRAFT
```

## 5. Co-author: when, and when not

Add `Co-Authored-By: Claude <model> <noreply@anthropic.com>` **only when
Claude wrote a non-trivial part of the diff being committed, and the design
behind it is not an RFC of the user's.**

Do not add it when:

| Case | Why |
| --- | --- |
| The user wrote the content: an RFC, an ADR, a design or doc they authored, code they typed | Claude reformatting, spell-checking or filing it is not authorship |
| The commit implements an RFC the user wrote | the design is theirs and they answer for all of it; Claude carrying it out is not co-authorship |
| Claude only reviewed, explained, ran commands or wrote the commit message | no line of the diff is Claude's |
| The commit is mechanical or generated: `chore(version)`, formatter run, lockfile bump, regenerated client or catalogue, revert, merge | a tool produced the diff |
| The repository is a third party's and its contribution rules refuse or do not mention AI attribution | follow their rules; ask the user when unsure |
| The user says no for this commit | their signature, their call |

When a commit mixes the user's content and Claude's code, propose the split
from step 1 so the trailer sits only on the commit it is true for. When in
doubt, leave the trailer out and say so in one line.

## Next

Pushed and ready for others to read: `weebo-mr`. CI running: `weebo-ci-watch`.
