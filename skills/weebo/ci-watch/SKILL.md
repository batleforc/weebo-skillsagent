---
name: weebo-ci-watch
description: >
  Watch a CI pipeline after a push on GitHub Actions, GitLab CI, Forgejo
  Actions or Bitbucket Pipelines, and handle a red one: wait without a sleep
  loop, read only the failing job's log, sort the failure into real bug, flake
  or infrastructure, reproduce it locally with the project's `task`, rerun at
  most once, never weaken a check to get green. Use after a push, when asked
  to "watch the CI", "surveille la CI", "pourquoi la pipeline est rouge", or
  when an MR is waiting on checks.
---

# Watching CI

## 1. Wait without polling by hand

Detect the forge as in `weebo-mr` §1, then:

| Forge | Status / wait | Failing log |
| --- | --- | --- |
| GitHub | `gh pr checks --watch --fail-fast` (or `gh run watch <id> --exit-status`) | `gh run view <id> --log-failed` |
| GitLab | `glab ci status --live` | `glab ci trace <job-id>` |
| Forgejo / Gitea | `GET /api/v1/repos/<owner>/<repo>/commits/<sha>/status` | the run page; ask the user for the failing step if the API gives no log |
| Bitbucket Cloud | `GET /2.0/repositories/<ws>/<repo>/commit/<sha>/statuses` | `GET .../pipelines/<uuid>/steps/<step-uuid>/log` |

Run the waiting command **in the background** and carry on with other work;
you are called back when it exits. Where only an API exists, check at the pace
the pipeline really moves (one check after its usual duration, not one a
minute). Never chain `sleep` calls.

Check the pipeline belongs to the commit you pushed (`git rev-parse HEAD`
against the run's SHA): a green run of the previous commit proves nothing.

## 2. Red: read, then sort

Read the failing job's log only, from the first error, not the last line.
Then name the failure before touching anything:

| Kind | Signs | Action |
| --- | --- | --- |
| Real | the failing step is a test, lint, build or audit, and it fails the same way locally | fix the cause (step 3) |
| Flake | passes locally, fails on timing, ordering, a port or a network call; has failed before on unrelated commits | rerun **once**; if it passes, propose an issue for the flaky test (`weebo-issue`) |
| Infrastructure | runner lost, registry or cache error, quota, expired token, timeout before any project code ran | rerun once; if it repeats, report it, do not edit the project |
| Configuration | the workflow file itself is wrong (bad path, missing secret, unsupported runner) | fix the workflow, in its own commit |

Rerun commands: `gh run rerun <id> --failed`, `glab ci retry <job-id>`; on
Forgejo and Bitbucket use the API or ask the user. A second rerun of the same
failure is not a strategy: stop and report.

## 3. Fix a real failure

1. Reproduce it locally with the same command the job runs, through the
   Taskfile (`task lint`, `task test`, `task audit`). If it does not
   reproduce, find the difference (tool version in `mise.toml`, OS, env,
   feature flags) before changing code.
2. Fix the root cause and check locally.
3. Prepare the commit with `weebo-commit`; the user pushes; watch again.

## 4. Never, to get green

- Skip, ignore or delete a failing test, or mark it flaky without evidence.
- Lower a threshold (coverage, audit severity, lint level) or add an
  `allow` / `ignore` / `continue-on-error` for the failing finding.
- Add `[skip ci]`, or push straight to the protected branch.
- Edit the pipeline so the failing job no longer runs.

If one of these is truly the right call (a CVE with no fix, a test of removed
behaviour), say why and let the user decide; record it with `weebo-issue`.

## 5. Report

One short report: pipeline and commit, verdict per failing job (kind, first
error line, cause), what was done, what is left. "Green" only when every
required check of the pushed commit has finished green.

## Next

Green and ready for review: `weebo-mr-review`.
