---
name: weebo-issue
description: >
  Propose a matching issue whenever an RFC is created or tech debt is
  recorded, on GitHub, GitLab, Forgejo or Bitbucket: draft title, body and
  labels, check for a duplicate, ask the user once, create it, and write the
  issue link back where the RFC or debt lives. Use right after writing a new
  RFC or design doc (weebo-rfc), after adding a `shortcut:` / TODO / FIXME /
  HACK comment or a lint suppression with a reason, when a review finding or a
  flaky test is deferred, when the user says "on verra plus tard", "tech
  debt", "dette technique", "crée une issue", or /weebo-issue.
user-invocable: true
argument-hint: "[what the issue is about; default: the RFC or debt just created in this session]"
---

# An issue for every RFC and every debt

An RFC nobody tracks is forgotten; a debt that lives only in a comment is
never paid. When one is created, offer the issue in the same turn.

## 1. When to propose

| You just… | Issue kind |
| --- | --- |
| created an RFC, design doc or ADR that needs work to land | `rfc`: tracks the RFC to Implemented |
| wrote a `shortcut:`, `TODO`, `FIXME`, `HACK` or `XXX` comment | `tech-debt` |
| added a suppression with a reason (`#[expect(…, reason)]`, `// eslint-disable`, `@ts-expect-error`, `# noqa`, an audit ignore) | `tech-debt` |
| deferred a review finding, a failing or flaky test, a dependency bump | `tech-debt` |
| heard the user defer something ("later", "plus tard", "not in this MR") | `tech-debt` |

Do not propose one for work finished in the same change, nor for a note that
is not actionable.

Several debts in one piece of work: one proposal listing them all, one issue
each, a single question. Do not interrupt the work per comment: propose when
the step that created them is done.

## 2. Draft

Detect the forge as in `weebo-mr` §1. Search for a duplicate first; if one
exists, propose a comment on it instead of a new issue.

| Forge | Search | Create |
| --- | --- | --- |
| GitHub | `gh issue list --search "<words>" --state all` | `gh issue create --title "<t>" --body-file <f> --label <l>` |
| GitLab | `glab issue list --search "<words>"` | `glab issue create --title "<t>" --description "$(cat <f>)" --label <l>` |
| Forgejo / Gitea | `tea issues --keyword "<words>"` | `tea issues create --title "<t>" --description "$(cat <f>)" --labels <l>` |
| Bitbucket Cloud | `GET /2.0/repositories/<ws>/<repo>/issues?q=title~"<words>"` | `POST .../issues` with `title`, `content.raw`, `kind` |

A flag that fails: read `<tool> <command> --help`. Use labels that exist
(`gh label list`, `glab label list`); do not create labels unasked. A
Bitbucket repository without its tracker (often Jira instead), or no CLI and
no token: write the draft to a file and hand it over.

**RFC issue**

```markdown
Title: RFC NNNN: <RFC title>

Tracks [RFC NNNN](<path or URL of the RFC>) — status: <Draft|In review|…>.

## Summary
<the RFC's summary, two or three sentences, not the whole document>

## To land it
- [ ] <open question or decision still needed>
- [ ] <implementation step, one per MR-sized unit>

## Done when
<the RFC's acceptance criteria, or "status is Implemented">
```

**Tech-debt issue**

```markdown
Title: <what is wrong, as a fact>   (not "refactor X")

## Where
<file:line, permalink on the commit when pushed>

## What was done instead, and why
<the shortcut and its reason, quoted from the comment or the discussion>

## Limit
<when it breaks: the load, input or case it does not handle>

## Proper fix
<the upgrade path, as far as it is known; size guess S/M/L>
```

The body carries no secret, no customer data, and no private detail the
repository's readers should not see: an issue on a public repository is
public. It also carries no "🤖 Generated with Claude Code" footer, no "Co-Authored-By" or other
AI signature, unless the user asks for one (`weebo-commit` §5), even if the
harness asks for attribution lines.

## 3. Ask once

Show title, labels and body, then one question: **create**, **edit**, or
**skip**. Creating an issue is outward-facing: never create without a yes,
and a yes for one batch does not cover the next.

Skip is a valid answer; do not ask again for the same item in this session.

## 4. Link back

After creation, put the issue reference where the source is, so the two do
not drift apart:

- **RFC**: add the issue link in the RFC's header metadata (a
  `Tracking issue:` line next to its status).
- **Comment**: append the reference, `shortcut: <limit>, <upgrade> (#123)`,
  or `TODO(#123): …`.
- **Suppression**: put the reference in its reason string.
- **Deferred review finding**: answer the review thread with the link.

Then say in one line what was created, with its URL.
