<!--
EXAMPLE PERSONA CATALOGUE, written for BatleHub (a self-hosted artifact
registry and proxy). Copy it to docs/personas.md in the target repo, keep the
personas that exist there, delete the others and this comment. An RFC's §2.P
names personas from this file; a persona an RFC needs and this file lacks is
added here in the same change. Each persona is stable across RFCs: an RFC
describes a journey, not the persona.
-->

# Personas

Who uses, operates or integrates with BatleHub. Each RFC's §2.P picks from
this list and draws the journey the change touches; it does not redescribe the
persona.

| Id | Persona | Kind | One line |
| --- | --- | --- | --- |
| P1 | Developer | human | pulls and publishes packages from a laptop |
| P2 | CI runner | machine | builds, pulls and publishes without a human |
| P3 | Operator | human | deploys, configures and keeps the instance up |
| P4 | Namespace admin | human | grants access and manages tokens for a team |
| P5 | Security officer | human | decides what may enter, audits what did |
| P6 | Air-gapped consumer | human or machine | works behind a network with no internet |
| P7 | Upstream registry | machine | crates.io, npmjs, Docker Hub, … that BatleHub proxies |

---

## P1 — Developer

- **Context**: a laptop, often behind a corporate proxy; one or more
  ecosystems (`cargo`, `npm`/`pnpm`, `pip`, `docker`); authenticated with a
  personal token or SSO.
- **Wants**: `cargo build` to just work through BatleHub, as fast as the public
  registry, with clear errors when a package is refused.
- **Uses**: the package manager's own config (`.cargo/config.toml`, `.npmrc`,
  `pip.conf`), the web UI to search and to create a token.
- **Frequency**: many times a day, mostly reads, occasional publish.
- **Cares about**: latency, error messages they can act on without an admin,
  never having to learn BatleHub's internals.
- **Does not**: configure upstreams, grant access, read audit logs.

## P2 — CI runner

- **Context**: an ephemeral pipeline job (GitHub Actions, GitLab CI, Tekton)
  with no human watching; a scoped token injected as a secret.
- **Wants**: deterministic pulls, reliable publishes, a failure that is an exit
  code and a log line, not a hang.
- **Uses**: the same package managers as P1, non-interactively; sometimes the
  API directly.
- **Frequency**: every build, in bursts; the heaviest load on the instance.
- **Cares about**: availability, rate limits it will not hit, retries that are
  safe (idempotent publish), tokens that do not expire mid-pipeline.
- **Does not**: read the UI, answer prompts.

## P3 — Operator

- **Context**: deploys BatleHub with Helm or the Containerfile; owns the
  config, storage, backups, upgrades; has shell access to the cluster.
- **Wants**: config that is validated at startup, warnings they actually see,
  metrics and alerts that say what broke.
- **Uses**: Helm values / TOML config, the admin page, Prometheus metrics,
  logs, the `task` and CLI tooling.
- **Frequency**: setup, upgrades, incidents; otherwise rarely.
- **Cares about**: safe defaults, reversible migrations, failure direction,
  capacity, no secret in logs.
- **Does not**: decide per-team access (P4) or policy (P5).

## P4 — Namespace admin

- **Context**: a team lead or platform engineer owning one or more namespaces.
- **Wants**: to give the right people and pipelines the right access, and to
  revoke it quickly.
- **Uses**: the web UI and API for grants, roles and tokens.
- **Frequency**: weekly, and on every arrival, departure or leak.
- **Cares about**: least privilege, seeing who has access, revocation that
  takes effect at once, tenants not seeing each other.
- **Does not**: operate the instance or change global policy.

## P5 — Security officer

- **Context**: owns the supply-chain policy; may be outside the dev team.
- **Wants**: to block known-bad packages, quarantine new ones, and prove after
  the fact what entered and who approved it.
- **Uses**: policy and quarantine settings, the audit trail, exports for
  compliance (CRA, NIS2, ISO 27001).
- **Frequency**: policy changes monthly; audits and incidents on demand.
- **Cares about**: controls that fail closed, a complete audit trail,
  overrides that are recorded with their author.
- **Does not**: pull or publish packages.

## P6 — Air-gapped consumer

- **Context**: a network with no route to the internet; packages arrive
  through an import (bundle, sneakernet, a mirror sync) prepared outside.
- **Wants**: everything P1 and P2 get, without BatleHub ever trying to reach
  an upstream.
- **Uses**: the same clients as P1/P2; the import tooling on the inside.
- **Frequency**: daily use, imports on a schedule.
- **Cares about**: no outbound request, ever; imports that are verified and
  complete; clear errors for a package not yet imported.
- **Does not**: get a fallback to the public registry.

## P7 — Upstream registry

- **Context**: a public or private registry BatleHub proxies or mirrors; not
  under our control and not trusted.
- **Wants** (its constraints): rate limits respected, its auth and caching
  headers honoured.
- **Uses**: answers BatleHub's requests.
- **Frequency**: on every cache miss and sync.
- **Cares about**: not being hammered by retry storms.
- **Threat note**: it can be down, slow or lying (tampered package, wrong
  checksum, redirect to a private address); §7.1 treats it as an untrusted
  boundary.

---

## Example journey

How an RFC's §2.P draws a journey for a persona above. Adding a new registry
format, for P2:

```mermaid
flowchart LR
    A["pipeline starts"] --> B["token from secret"] --> C["new format client<br/>points at BatleHub"]:::new --> D{"grant on namespace?"}
    D -->|yes| E["artifact served<br/>or proxied"] --> F["build green"]
    D -->|no| G["403, exit code ≠ 0"]
    classDef new stroke-width:3px
```

The client config step is new; the grant check and the refusal are the ones
§6.P proves.
