## 1. Capture the current runtime contract

- [ ] 1.1 Add isolated tests that record the current shared PostgreSQL/Redis variables, `{workspace}_{project}` database name, and Redis key prefix.
- [ ] 1.2 Add service-spawn fixtures that prove backend allocations produce `APP_HOST`/`APP_PORT` and frontend allocations produce `FRONTEND_PORT`.
- [ ] 1.3 Inventory every obsolete Axum port, `_local`, `.env` repair, and per-project backing-service passage before editing the standard.

## 2. Reconcile Axum guidance and templates

- [ ] 2.1 Rewrite the local-infrastructure and port sections of `BACKEND_TEMPLATE_STANDARD.md` to consume PM's shared services and injected variables (D1).
- [ ] 2.2 Update the Axum environment examples to use `{workspace}_{project}`, `REDIS_KEY_PREFIX`, `APP_HOST`, and `APP_PORT` without a handwritten allocation range or repair script (D1).
- [ ] 2.3 Reconcile `configs/rust/axum/Dockerfile` with the documented container fallback, locked Cargo build, non-root runtime, and runtime port contract (D4).
- [ ] 2.4 Add Axum template fixture tests covering locked build inputs, absence of baked secrets, and absence of a PM local host-port claim.

## 3. Reconcile Next.js runtime and templates

- [ ] 3.1 Add the allowlisted Next.js adapter that sets `PORT` equal to the service's PM-assigned `FRONTEND_PORT` without invoking a shell (D2).
- [ ] 3.2 Preserve the adapter for an explicit `dev_cmd` when the resolved service framework is still `nextjs`, and add regression tests (D2).
- [ ] 3.3 Convert `configs/ts/nextjs/Dockerfile` to Corepack/pnpm, `pnpm-lock.yaml`, frozen install, `pnpm build`, standalone output, and a runtime `PORT` fallback (D3).
- [ ] 3.4 Add deterministic diagnostics for conflicting non-pnpm lockfiles without deleting or rewriting them.
- [ ] 3.5 Add Next.js fixture tests for local Turbopack startup, port consumption, frozen container install, standalone output, and non-root runtime.

## 4. Documentation and compatibility

- [ ] 4.1 Rebase the expanded Next.js requirement after `repair-current-spec-documentation` archives, then update README/project documentation only after executable behavior and bundled files agree.
- [ ] 4.2 Document container-port versus PM local-host-port scope and the explicit migration path for existing Next.js lockfiles.
- [ ] 4.3 Confirm explicit service commands, `.project.yaml` files that omit framework metadata, and non-Next frontend frameworks remain backward compatible.
- [ ] 4.4 Keep guide availability and recorded application distinct from a standards-compliance result in documentation and portfolio fixtures (D5).

## 5. Final verification

- [ ] 5.1 Run Rust unit/integration tests with an isolated `PM_CONFIG_DIR` and no writes outside test roots.
- [ ] 5.2 Build the Axum and Next.js fixtures with locked dependency modes and run their assigned-port smoke tests.
- [ ] 5.3 Run formatting, lint, documentation-link, OpenSpec structure, and source-drift checks.
- [ ] 5.4 Record migration notes and archive only after all three modified capability deltas match current behavior.
