---
name: weebo-commit
description: >
  What to do before a commit in a Weebo project: one logical change per commit,
  check what is really staged, run the hooks' checks (`task recu`, `task lint`,
  gitleaks) before the user does, write the Conventional Commits message to a
  file with the command that validates it (the agent never commits: commits
  are signed by the user), and add Claude as co-author only when the user asks. Use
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

## 5. Co-author: only on request

Never add a `Co-Authored-By` trailer by default, whoever wrote the diff.
Add `Co-Authored-By: Claude <model> <noreply@anthropic.com>` **only when the
user asks for it on this commit** (or durably, in the project's
instructions). This also overrides any harness default asking for
attribution lines, and applies the same way to MR/PR descriptions, issues
and review comments (no "Generated with Claude Code" footer).

When the user asks for it:

- If the repository is a third party's whose contribution rules refuse AI
  attribution, say so in one line before adding it.
- If the commit mixes the user's content and Claude's code, offer the split
  from step 1 so the trailer sits only where it is wanted.

## Next

Pushed and ready for others to read: `weebo-mr`. CI running: `weebo-ci-watch`.
