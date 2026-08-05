## Context

PM selects a service port before spawning the service and injects the
environment variable associated with its `port_kind`. The canonical PM
variables are `APP_PORT` for a backend, `FRONTEND_PORT` for a frontend, and
`LOCAL_INFRA_PORT` for other local infrastructure. It also injects shared
PostgreSQL/Redis connection data and the normalized project database name.

Axum applications can consume `APP_HOST` and `APP_PORT` directly. Next.js
normally consumes `PORT`, not `FRONTEND_PORT`, and PM executes `dev_cmd` as a
program plus arguments rather than through a shell, so shell-variable
interpolation in the default command is not a safe adapter.

The source tree also has a package-manager split: `.npmrc` and runtime
documentation select pnpm, while the Next.js Dockerfile selects npm. The Axum
Dockerfile's fixed port does not match the standard's production fallback.

## Decisions

### D1 — Delivered PM runtime behavior is the reconciliation baseline

The change SHALL align guides and templates to the current version 2 port
registry and orchestrator behavior. It SHALL NOT reintroduce per-project
PostgreSQL/Redis allocations, `_local` database names, a handwritten port
registry, or `.env` repair scripts.

The Axum standard will describe:

- one shared local PostgreSQL and Redis endpoint;
- `{workspace}_{project}` database naming and
  `{workspace}:{project}` Redis key prefixes;
- `DATABASE_URL`, `REDIS_URL`, `LOCAL_POSTGRES_PORT`,
  `LOCAL_REDIS_PORT`, and `REDIS_KEY_PREFIX` supplied by `pm run`;
- `APP_HOST` and `APP_PORT` supplied for a backend service;
- application-owned `.env` values as optional non-PM fallback only.

### D2 — PM keeps canonical variables and adds narrow framework adapters

`FRONTEND_PORT` remains the PM-owned allocation variable. Immediately before
spawning a Next.js service, PM will additionally set `PORT` to the same value.
The adapter is derived from the resolved framework and current service
allocation; it is not persisted.

Axum needs no alias: the generated application and guide consume `APP_HOST` and
`APP_PORT`. Explicit service environment configured in a future schema is out
of scope. A user-provided `dev_cmd` does not disable the safe framework adapter
when the resolved framework remains `nextjs`.

This avoids shell expansion, keeps argument parsing unchanged, and preserves
the canonical PM variable for diagnostics and other frontend frameworks.

### D3 — Next.js has one package-manager and lockfile contract

Generated Next.js projects use:

- Corepack with a pinned `packageManager` entry;
- `pnpm-lock.yaml`;
- `pnpm install --frozen-lockfile` in the dependency stage;
- `pnpm build` in the build stage;
- `output: "standalone"` and the standalone Node server in the runtime stage;
- `PORT` as the container runtime port, with a documented production fallback.

The init/check path will diagnose npm, Yarn, or Bun lockfiles for a
pnpm-governed template. It will not remove or rewrite them without an explicit
project migration.

### D4 — Docker defaults and PM local ports are different scopes

A Docker image MAY document a fixed container fallback such as `8080` or
`3000`; that value is not a host-port allocation and is not copied into
`ports.json`. Generated applications MUST honor the relevant runtime variable,
and deployment tooling remains responsible for mapping a host port.

For local non-container execution, only the value assigned and injected by PM
is authoritative. Tests will distinguish these scopes so an `EXPOSE` line is
not mistaken for a PM allocation.

### D5 — Guide availability is not compliance

The portfolio may continue to show that a bundled Axum or Next.js guide exists
and that a repo-spec version was previously recorded. This change does not add
a compliance result. Documentation and UI labels must retain that distinction.

## Migration

1. Add contract tests for the current PM environment before changing guidance.
2. Add the Next.js `PORT` adapter without changing `FRONTEND_PORT`.
3. update bundled Dockerfiles and their fixture tests.
4. Reconcile the Axum standard and current documentation.
5. Generate or migrate sample projects in temporary repositories and verify
   their build/start contracts.

Existing explicit service commands and application-owned Dockerfiles are not
mutated. Projects that want the updated files use the existing preview/diff
and project sync workflow.

## Failure Isolation and Security

- Framework adapters SHALL add only allowlisted, non-secret values derived
  from the assigned port.
- Logs and dashboard projections SHALL continue to omit environment values.
- A missing package manager, invalid lockfile, or failed container build SHALL
  fail the scoped check without modifying project files.
- PM SHALL invoke pnpm and service commands without an added shell layer.
- Shared connection credentials remain governed by the existing local
  development contract and SHALL not be copied into generated images.

## Rejected Alternatives

- **Put `$FRONTEND_PORT` in `dev_cmd`:** PM does not invoke service commands
  through a shell, so expansion would be unreliable and adding a shell would
  broaden injection risk.
- **Rename `FRONTEND_PORT` to `PORT`:** this breaks PM's framework-neutral
  public environment contract and existing projects.
- **Keep npm only inside Docker:** local and container dependency graphs could
  diverge and the wrong lockfile would become authoritative.
- **Restore per-project database/cache containers:** this conflicts with the
  delivered shared-infrastructure model and increases local port pressure.
- **Treat `EXPOSE` as local port assignment:** container metadata does not
  allocate a host listener and cannot replace PM's registry.

## Verification

- Unit tests for framework-variable projection and explicit-command behavior.
- Integration tests with isolated `PM_CONFIG_DIR` and PM-assigned frontend and
  backend ports.
- Fixture checks that an Axum service binds from `APP_HOST`/`APP_PORT` and a
  Next.js fixture observes equal `FRONTEND_PORT`/`PORT`.
- Dockerfile structure tests and real container builds where CI supports them.
- `pnpm install --frozen-lockfile`, `pnpm build`, `cargo build --locked`, and
  source-tree checks that forbid obsolete lockfile/port guidance.
- Documentation link checks and a review that no standards-compliance claim
  was introduced.
