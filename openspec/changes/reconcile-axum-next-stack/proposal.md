## Why

PM already has a delivered runtime contract for shared PostgreSQL and Redis,
project-scoped database names, injected service ports, and framework defaults.
The checked-in Axum standard and bundled Axum/Next.js templates do not fully
match that contract:

- the Axum standard still assigns per-project database/cache ports, rewrites
  `.env`, and uses an obsolete `_local` database suffix;
- the Axum Dockerfile exposes a fixed application port unrelated to the
  documented container default or PM's `APP_PORT`;
- the Next.js runtime uses pnpm and Turbopack while its Dockerfile installs and
  builds with npm and `package-lock.json`;
- PM injects `FRONTEND_PORT`, but the Next.js CLI consumes `PORT` unless given
  an explicit port argument.

Until these artifacts agree, PM can report that a guide is available but
cannot define a versioned compliance check for projects that adopt it.

## What Changes

- Reconcile `BACKEND_TEMPLATE_STANDARD.md` with the current
  `local-port-management` contract: shared PostgreSQL/Redis, database name
  `{workspace}_{project}`, `REDIS_KEY_PREFIX`, and runtime environment
  injection by `pm run`.
- Make the Axum guide and bundled Dockerfile use `APP_HOST` and `APP_PORT`
  without assigning or repairing stable local ports in project files.
- Add an explicit framework-port adapter so a Next.js service receives `PORT`
  equal to its PM-assigned `FRONTEND_PORT`, while Axum continues to receive
  `APP_HOST` and `APP_PORT`.
- Convert the bundled Next.js Dockerfile to Corepack/pnpm,
  `pnpm-lock.yaml`, frozen installation, `pnpm build`, and standalone output.
- Add contract fixtures that exercise generated Axum and Next.js projects
  through the same environment contract used by `pm run`.
- Update current documentation only after the executable and bundled templates
  agree.

## Capabilities

### Modified Capabilities

- `local-dev-orchestrator`: framework defaults and assigned-port adapters for
  Axum and Next.js services.
- `local-port-management`: the Axum standard consumes the delivered shared
  infrastructure and injected-environment contract instead of defining a
  second allocator.
- `bundled-templates`: Axum and Next.js Docker templates use the recorded
  package-manager, lockfile, build, and runtime-port conventions.

### New Capabilities

- None.

## Source-of-Truth Boundaries

- `local-port-management` remains authoritative for port classes, database
  naming, and shared-infrastructure environment values.
- `local-dev-orchestrator` remains authoritative for service spawning,
  framework defaults, and per-service environment adapters.
- `.project.yaml` records service intent; it does not persist an assigned port.
- `ports.json` records PM allocations; `.env` is application-owned and SHALL
  NOT be rewritten by PM to repair a collision.
- The bundled manifests and Dockerfiles are generated-project inputs, while
  `BACKEND_TEMPLATE_STANDARD.md` is the human-facing Axum standard.

## Impact

- Rust service startup and tests under `src/commands/orchestrator.rs`,
  `src/commands/run.rs`, and framework defaults in `src/project.rs`.
- Bundled templates under `configs/rust/axum/` and `configs/ts/nextjs/`.
- The Axum standard, README, and project configuration documentation.
- Existing projects with explicit `dev_cmd` values remain valid. Existing
  lockfiles are not deleted automatically; adoption diagnostics identify a
  conflicting Next.js lockfile and require an explicit project migration.

## Non-Goals

- Allocating new PostgreSQL or Redis instances per project.
- Rewriting `.env`, application source, existing lockfiles, or user-owned
  Dockerfiles during `pm run`.
- Defining cloud deployment, secret-manager, TLS, or production database
  topology beyond the existing guide boundary.
- Automatically declaring a repository compliant with the Axum or Next.js
  guide; a separate versioned compliance checker is still required.
- Changing the bundled-config release packaging contract; that is owned by
  `embed-bundled-configs`.
- Correcting the old `configs/typescript/nextjs/` current-spec path; the
  prerequisite `repair-current-spec-documentation` change owns that cleanup,
  and this change rebases on its corrected requirement.
