# weebo-skillsagent

One repository holding the agent skills used across every project, plus
`wska` — the CLI that links a chosen subset into a project or into the user's
global provider skills directory.

It replaces `batleforc/weebo-skills` (now deleted),
which published skills as a plugin marketplace and is abandoned.

## How it works

A skill is a plain directory containing a `SKILL.md`. `wska install` symlinks
the directories named by a profile into the target provider's skills directory, so
editing a skill here is live in every target immediately, with no reinstall
step.

Two items cannot be symlinked, because each writes state coupled to the project
it is installed in: `bmad` renders per-project snapshots from an
installer-generated `_bmad/config.toml`, and `graphify` is installed by pipx and
writes its own skill directory. Both are declared as installers in
`vendor.toml`, and `wska` shells out to them instead of linking.

## Quick start

Requires the toolchain from `mise.toml` (`task mise:install`), which brings
Rust, Task, cocogitto and most of what the items themselves need: `node`, `uv`,
`graphify`, `gitleaks`, `cargo-audit`.

```bash
task init                                         # full bootstrap: mise, plugins, hooks, all items into this repo
task skills:install PROFILE=design                # one profile into this repo's .claude/, recorded in .claude/wska.toml
task skills:add ITEM=weebo-techdoc               # add one skill to what .claude/wska.toml already records
task skills:remove ITEM=weebo-techdoc            # and drop it again
task skills:install PROFILE=frontend SCOPE=user   # the same into ~/.claude/
task skills:update                                # git pull --ff-only the items repo, then re-apply .claude/wska.toml
task skills:status                                # what is linked where
task skills:doctor                                # can each item actually work on this machine
wska --agent claude mcp setup                     # interactive MCP configuration form
```

To use the skills from **another project**, install the released binary and run
`wska install` there — it clones this repo on first use; see
[Using wska in another project](docs/content/docs/wska.md#using-wska-in-another-project).
For a fork, set `repository = "https://github.com/you/your-items"` in the
project's `.claude/wska.toml`; the committed selection then works on another
machine without a manually exported `WSKA_REPO`.
Releases are cut with `task release`; see [Releasing](docs/content/docs/wska.md#releasing).

Install is idempotent — run it twice and the second run changes nothing — and it
never writes over a path it does not own. A real directory, or a symlink
pointing outside this repo, is refused and named rather than replaced.

Installers run by default from the Task wrapper; pass `RUN_INSTALLERS=0` to link
only. The bare CLI is the other way round: installers are skipped unless you
pass `--run-installers`.

## Profiles

Declared in [`profiles.toml`](profiles.toml). Scope is never recorded there, so
one profile serves both `--scope project` and `--scope user`.

| Profile    | Includes  | Adds                                       |
| ---------- | --------- | ------------------------------------------ |
| `base`     | —         | `wska`, `weebo-guideline`, `ponytail`, `ponytail-plugin`, `grill-me`, `grilling`, `weebo-dum-e`, `graphify`, `rtk`, `weebo-hud` |
| `practice` | `base`    | `weebo-commit`, `weebo-mr`, `weebo-ci-watch`, `weebo-mr-review`, `weebo-code-grading`, `weebo-issue`, `weebo-comment-hater`, `weebo-adr` |
| `review`   | `practice` | `judge`, `doc-review`, `diff-review`      |
| `weebo`    | `practice` | `weebo-good-practice`, `weebo-testing`, `nr-check`, `weebo-taskfile-mise`, `weebo-security`, `weebo-deps`, `weebo-containerfile`, `weebo-api-contract`, `weebo-release`, `weebo-cde` |
| `planning` | `practice` | `bmad`, `weebo-rfc`, `judge`              |
| `fleet`    | `practice` | `weebo-health`, `weebo-mission`           |
| `design`   | `base`    | `frontend-design`, `theme-factory`, `impeccable`, `batlehub-design` |
| `frontend` | `design`  | `webapp-testing`                           |
| `game-design` | `frontend` | `bmad-gds`, `blender-image-to-3d`, `3dviz-pro-max` |
| `game-dev` | `base`    | `gamedev`, `ccgs`                          |
| `mcp`      | `base`    | `mcp-builder`, `mlab`                      |
| `docs`     | `base`    | `weebo-techdoc`                            |
| `pstack`   | `base`    | `pstack`                                   |

Which to pick: [Choosing profiles](docs/content/docs/profiles.md).

`game-design` carries BMGD (bmad's game dev studio module) as its own item,
`bmad-gds`, because the bmad installer takes `--modules` as the whole install:
that command names `bmm,gds` so BMM survives. Installing `planning` and
`game-design` together runs that installer twice — pick one.

Its two 3D voices are deliberate, the way `design` carries three UI ones:
`blender-image-to-3d` is a gated reference-image-to-game-asset pipeline,
`3dviz-pro-max` is broader scene and Three.js work. The latter is 12 MB of
catalog and kit templates — drop it from the profile if your project has no use
for it.

`game-dev` is for a game in a real engine. `gamedev` is a plugin whose single
listed skill, `gamedev:router`, reads the right ones among 79 engine and
discipline skills. `ccgs` (Claude Code Game Studios) copies a whole studio
template into the project: 78 skills, 49 agents, hooks, `project.yaml`, design
and production folders. It is heavy and opinionated; for engine knowledge alone,
add `--item gamedev` instead of the profile. Do not combine `game-dev` with
`game-design` or `planning`: `ccgs` and bmad are competing processes.

`base` carries what every project gets, whatever its language: the working
rules (`weebo-guideline`), the graph (`graphify`), the output filter (`rtk`),
lazy-dev mode (`ponytail`) and the grilling interview. The Rust + TS rules
(`weebo-good-practice`, `weebo-testing`, `nr-check`) are in `weebo`.
`grill-me` is a three-line shim whose body is "call the Skill tool with
grilling", so the pair travels together. Ponytail's five companion skills are
vendored but not in `base` — add the one you want to a profile.

Upstream ships ponytail as a Claude plugin whose hooks arm ponytail mode at
session start. Vendoring carries the skills only: `ponytail` is invoked as a
skill rather than armed by a hook, and `ponytail-gain` has no benchmark data to
read. `base` therefore also installs `ponytail-plugin`, the upstream plugin,
which keeps the hook (and the benchmarks) in project scope.

`design` overlaps deliberately: `frontend-design` and `theme-factory` are
references, `impeccable` is opinionated. Loading all three gives three voices
that can disagree — trim to the one you trust per project.

`PROFILE=all` is reserved and means every item in the repo; a profile may not be
named `all`.

## Items

Every item, with its kind, source, licence, required tools, profiles and
description, is listed in the [catalogue](docs/content/docs/catalog.md). That
page is generated from `skills/`, `agents/`, `profiles.toml` and `vendor.toml`
by `task recu` (`wska catalog`), which the pre-commit hook runs: never edit it.

Requirements are hand-maintained in `vendor.toml`'s `[requires]` table — `wska`
reads it, it does not infer anything — so an upstream that starts shelling out
to something new goes unnoticed until that table is updated. `task
skills:doctor` checks the table against this machine.

Most of those tools come from `mise.toml`. The ones that do not are a Chrome-ish
browser, Blender (`blender-image-to-3d` also accepts `$BLENDER_BIN`, which
`doctor` cannot see) and Playwright for Python — install the latter with `pip install
playwright && playwright install chromium`. `doctor` can see the Python module
but not the browser binaries it downloads, so a green `webapp-testing` row is
necessary and not sufficient.

Vendored skills are checked in under `skills/`, with their upstream commit and a
content hash recorded in `vendor.toml`. `task skills:sync` fast-forwards them;
`task skills:sync:check` reports drift without writing. Licence texts that do
not live inside the vendored subtree are kept in `LICENSES/`.

## Layout

```
skills/              vendored and authored skills, one directory each
skills/weebo/        the weebo-* skills, grouped: weebo/<x> is the item weebo-<x>
plugins/             vendored Claude Code plugins (pstack, diff-review, ponytail, gamedev), one directory each: items installed from this clone
templates/ccgs/      vendored project template (upstream/) and the installer that copies it into a target
agents/              Claude agents, one directory each (agents/<name>/<name>.md)
judge/               the judge CLI: headless review gates (Python, uv)
crates/wska/         the CLI
profiles.toml        named sets of items
vendor.toml          provenance, installers, per-item tool requirements
.tasks/skills.yaml   the task wrappers
docs/                documentation
LICENSES/            licence texts for vendored skills that need them
```

`mcp/` is reserved: it needs config merging into `.mcp.json` and is specified
but not built. Agents link into `.claude/agents/<name>/`, where Claude Code finds
them.

`.claude/skills/` is gitignored — it is generated output, the links `wska`
writes into this repo as its own target.

## Documentation

- [`docs/content/docs/judge.md`](docs/content/docs/judge.md) — the judge CLI: rfc-ready, doc-review, the
  report and exit-code contract, question files.
- [`docs/content/docs/guide.md`](docs/content/docs/guide.md) — wska by use case, from a new project
  to troubleshooting.
- [`docs/content/docs/wska.md`](docs/content/docs/wska.md) — CLI and config reference: every command, the
  ownership model, both TOML schemas, sync semantics, exit codes.
- [`docs/content/docs/superpowers/`](docs/content/docs/superpowers/) — the design spec, the implementation
  plan, and the findings deliberately left unfixed.

## Development

```bash
task skills:test   # cargo test -p wska
task agent:test    # judge's pytest suite (no key, network or LLM)
task lint          # cargo fmt --check, clippy -D warnings, ruff on judge/
task audit         # cargo audit, vendored drift and licence check, pip-audit on judge/
```

Commits follow [Conventional Commits](https://www.conventionalcommits.org),
enforced by cocogitto (`cog.toml`). The pre-commit hook runs `task recu`, `task
lint`, gitleaks and the whitespace scripts; the commit-msg hook runs `cog
verify`. Commits must be signed and signed-off by the repository owner.

## Licence

This repository is [Apache-2.0](LICENSE.md). Vendored skills keep their own
licence, recorded per source in `vendor.toml` — `Apache-2.0` or `MIT`
depending on the source.
