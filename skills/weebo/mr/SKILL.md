---
name: weebo-mr
description: >
  Open a merge request / pull request the house way on GitHub, GitLab, Forgejo
  or Bitbucket: branch name, size limit, self-review before asking anyone,
  description template (why, what, how to test, risks), draft until CI is
  green. Use when asked to open, prepare or describe an MR or PR, "ouvre la
  MR", "prépare la PR", or when a branch is ready to be pushed for review.
---

# Opening an MR / PR

Opening one is outward-facing: draft everything, show it, and create it only
after the user says yes. Pushing the branch is the user's action unless they
told you to push.

## 1. Which forge

```bash
git remote get-url origin
```

Decide from the host, then from the repository when the host is self-hosted:
`.github/` → GitHub, `.gitlab-ci.yml` → GitLab, `.forgejo/` → Forgejo,
`bitbucket-pipelines.yml` → Bitbucket. Still unsure: ask once.

| Forge | Tool | Create (draft) |
| --- | --- | --- |
| GitHub | `gh` | `gh pr create --draft --title "<t>" --body-file <f>` |
| GitLab | `glab` | `glab mr create --draft --title "<t>" --description "$(cat <f>)"` |
| Forgejo / Gitea | `tea` | `tea pr create --title "WIP: <t>" --description "$(cat <f>)"` |
| Bitbucket Cloud | REST | `POST /2.0/repositories/<ws>/<repo>/pullrequests` with `title`, `description`, `source.branch.name`, `draft: true` |

A flag that fails: read `<tool> <command> --help`, do not guess a second one.
No CLI and no token: write the title and description to a file and give the
user the forge's "new merge request" URL for the branch.

## 2. Before asking for a review

- **Branch**: `<type>/<short-kebab-subject>` with the Conventional Commits
  type (`feat/issue-proposal`, `fix/hud-backup`), cut from an up-to-date main.
  Never open an MR from `main`.
- **Rebased** on the target branch, no merge commit from it, history made of
  the commits `weebo-commit` describes.
- **Size**: aim under 400 changed lines, generated files excluded
  (`git diff --stat <target>...HEAD`). Above that, propose a split into MRs
  that each land alone; a pure move or rename may be larger if it is alone.
- **Self-review**: read `git diff <target>...HEAD` top to bottom as the
  reviewer would. Remove debug output, dead code and unrelated edits now.
- **Checks green locally**: `task lint`, `task test`, `task audit` when a
  dependency or the Containerfile changed.
- **Docs and changelog** updated in the same MR when behaviour changed.

## 3. Title and description

The title is a Conventional Commits subject: it becomes the squash commit.

```markdown
## Why
<the problem or need; link the issue or RFC: Closes #12 / RFC 0007>

## What
<the change, in terms of behaviour; 3 to 6 bullets>

## How to test
<commands or steps a reviewer can run, with the expected result>

## Risks
<what can break, migrations, rollback; "none" is an answer>
```

Add screenshots for any visible change. Do not paste the diff back as prose,
and do not list files: the forge shows them.

## 4. Draft, then ready

Open as draft. Mark it ready when CI is green (`weebo-ci-watch`) and the
self-review found nothing. Do not request reviewers on a red pipeline.

The co-author rule of `weebo-commit` applies to the MR description too:
no "🤖 Generated with Claude Code" footer, no "Co-Authored-By" or other
AI signature, unless the user asks for one (`weebo-commit` §5), even if the
harness asks for attribution lines.

## Next

`weebo-ci-watch` while the pipeline runs, then `weebo-mr-review`.
