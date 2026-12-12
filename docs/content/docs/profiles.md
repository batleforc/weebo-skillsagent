---
title: "Choosing profiles"
---

A profile is a named set of items in [`profiles.toml`](https://github.com/batleforc/weebo-skillsagent/blob/main/profiles.toml).
Profiles stack: each one includes the layer below it, so a project usually
records one or two profiles, not five. The full list of items per profile is
in the [catalogue](./catalog.md).

## The layers

```
base ── practice ─┬─ review     mechanised reviewers
                  ├─ weebo      Rust + TS house stack
                  ├─ planning   RFCs, bmad
                  └─ fleet      weebo-agent fleet maintenance
base ─┬─ design ── frontend ── game-design
      ├─ game-dev
      ├─ docs
      ├─ mcp
      └─ pstack
```

| Profile | Brings | Pick it when |
| --- | --- | --- |
| `base` | wska, weebo-guideline, ponytail, grilling, weebo-dum-e, graphify, rtk, weebo-hud | always; every other profile includes it |
| `practice` | weebo-commit, weebo-mr, weebo-ci-watch, weebo-mr-review, weebo-code-grading, weebo-issue, weebo-comment-hater, weebo-adr | the project lives in git and gets commits and MRs (any language, any forge) |
| `review` | judge, doc-review agent, diff-review pane | you want reviews backed by gates and a review pane, not only the review skill |
| `weebo` | weebo-good-practice, weebo-testing, nr-check, Taskfile/mise, security, deps, Containerfile, API contract, release, CDE | the project uses the house Rust + TS stack |
| `planning` | bmad, weebo-rfc, judge | the work starts from an RFC or a bmad plan |
| `fleet` | weebo-health, weebo-mission | you write weebo-agent missions or fix a health-scorecard row |
| `design` | frontend-design, theme-factory, impeccable, batlehub-design | you design a UI; trim the three voices to the one you trust |
| `frontend` | design + webapp-testing | you build and check a web UI |
| `game-design` | frontend + bmad-gds, blender-image-to-3d, 3dviz-pro-max | a browser game; do not add `planning` on top, bmad-gds already runs bmad |
| `game-dev` | gamedev plugin, ccgs studio template | a game in Godot, Unity, Unreal, Bevy, Phaser…; do not add `game-design` or `planning`, bmad and ccgs compete. Engine knowledge only: `--item gamedev` |
| `docs` | weebo-techdoc | the project needs a `docs/techdoc/` for the IDP |
| `mcp` | mcp-builder, mlab | you build or test an MCP server |
| `pstack` | the pstack plugin (~60 skills) | you adopt the whole pstack way of working; it is not a helper |

## Picking, step by step

1. **Start from what the repository is.**
   - Rust and/or TS project on the house stack: `weebo`.
   - Any other code in git (Python, Go, scripts, a Helm repo): `practice`.
   - Not a git project, or a one-off sandbox: `base`.
2. **Add what the work needs**, one profile per need:
   - designing before building: `planning`;
   - review gates in CI or hooks: `review`;
   - a UI: `frontend` (or `design` for mock-ups only);
   - a browser game planned with bmad: `game-design`;
   - a game in a real engine, run as a studio: `game-dev`;
   - IDP documentation: `docs`;
   - an MCP server: `mcp`;
   - fleet missions: `fleet`.
3. **Add single items with `--item`** rather than a whole profile for one skill:
   `weebo-helm` when the project ships a chart, `weebo-techdoc` alone, and so on.
4. **Check before writing**: `wska install --profile <a> --profile <b> --dry-run`.

Includes are followed and duplicates merged, so `weebo` + `review` installs
`practice` and `base` once.

## Common selections

| Project | Selection |
| --- | --- |
| A Rust + TS service | `weebo`, plus `review` when CI runs judge |
| A Rust + TS service with a web UI | `weebo`, `frontend` |
| This repository (skills, wska, judge) | `weebo`, `review` |
| A Python tool or a Go service | `practice` |
| A repo of RFCs and design docs | `planning` |
| A browser game | `game-design`, plus `practice` if it is in git |
| A Godot, Unity, Unreal or Bevy game | `game-dev`, plus `practice` if it is in git |
| Your user scope (`--scope user`) | `base`: the tools you want in every session, wherever you are |

## Project scope or user scope

Profiles do not record a scope: the same profile works for both.

- **User scope** (`--scope user`): `base`, so wska, the working rules and
  weebo-hud follow you everywhere. weebo-hud is user-scope only; a
  project-scope install skips it with a note.
- **Project scope** (default): what this repository needs, recorded in its
  `.claude/wska.toml` and committed, so the next clone gets the same set with
  a bare `wska install`.

## Changing your selection

```bash
wska add --profile review            # add a profile to the recorded selection
wska remove --profile design         # drop one; its links are removed
wska install --profile weebo         # replace the whole selection
```

A re-install removes every link wska owns that the selection no longer asks
for. Before 2026-12, `base` also carried `weebo-good-practice`,
`weebo-testing` and `nr-check`: a project that recorded `base` alone loses
them on its next install or update. Record `weebo` (Rust + TS) or add them with
`--item` to keep them.
