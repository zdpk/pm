## 1. Declaration read path (`src/models.rs`, `src/commands/proxy/dashboard.rs`)

- [ ] 1.1 Add a read-only accessor that loads `ports.json` into `PortsData` without allocating, repairing, or normalizing, and returns a typed error instead of panicking on malformed input (D1, D5).
- [ ] 1.2 Add a unit test asserting the accessor leaves the file byte-identical, including when the file is malformed (D5).
- [ ] 1.3 Add `DeclaredService { workspace, project, service, kind, port }` derived from `PortsData`, excluding `PortKind::Infra` (D1).
- [ ] 1.4 Filter declared services to projects present in `manifest.json`; unit test that a project absent from the manifest is excluded (Scenario: an unmanaged project is excluded).

## 2. Lifecycle state and the join (`src/commands/proxy/dashboard.rs`)

- [ ] 2.1 Add `AppLifecycle { Running, Stopped, NeverStarted }` and derive it from record presence plus the existing liveness probe; do not probe when there is no PID (D2, Verification consequences).
- [ ] 2.2 Invert the enumeration: build the entry set as the union of declared services and tracked processes, keyed by `(workspace, project, service)` (D4).
- [ ] 2.3 Keep a tracked process whose declaration is absent, reporting its runtime kind and no allocation (Scenario: a live process whose declaration was removed stays visible).
- [ ] 2.4 Report the allocation from `ports.json` as `upstream_port` for a declared service with no runtime record (D3).
- [ ] 2.5 Exclude `never_started` from `attention_count`; keep stale-record attention behaviour unchanged (Operational consequences).
- [ ] 2.6 Preserve deterministic ordering across the enlarged set and keep alias deduplication intact (Scenario: dashboard deduplicates hostname aliases).

## 3. Schema v2 (`src/commands/proxy/dashboard.rs`)

- [ ] 3.1 Make `DashboardApp.pid`, `.started_at`, and `.mode` `Option`, each `skip_serializing_if = "Option::is_none"` (D3).
- [ ] 3.2 Add `DashboardApp.state` and bump `DASHBOARD_SCHEMA_VERSION` to `2` (D3).
- [ ] 3.3 Add a `degraded` flag to `DashboardSnapshot`, set when the declaration read failed (D4).
- [ ] 3.4 Contract test: a `never_started` entry omits `pid`, `started_at`, and `mode` rather than emitting sentinels (Scenario: dashboard data API is versioned and read-only).
- [ ] 3.5 Contract test: malformed `ports.json` yields `200`, the tracked process, and `degraded: true` (Scenario: unreadable port allocations degrade rather than fail).

## 4. Regression coverage for the reported defect

- [ ] 4.1 Fixture with two dead frontends, one with a runtime record and one without; assert both appear and neither is `running` (Scenario: visibility does not depend on how a service ended).
- [ ] 4.2 Fixture with a declared, allocated, never-run frontend; assert presence, state, port, and that it is not counted as attention (Scenario: a declared service that has never run is listed).
- [ ] 4.3 Assert `GET /api/dashboard` leaves all five state files byte-identical (Scenario: serving the dashboard does not mutate PM state).

## 5. Dashboard UI (`dashboard-ui/src/`)

- [ ] 5.1 Extend the `DashboardApp` type in `src/dashboard.ts` with `state` and optional `pid`, `started_at`, `mode`; make the optionality explicit at the type level rather than defaulted on read (D3).
- [ ] 5.2 Render a `never_started` frontend as an unavailable card, reusing the existing unavailable presentation rather than adding a variant (Scenario: a declared service that has never run is listed).
- [ ] 5.3 Render `stopped` and `never_started` distinguishably by shape, not tone alone, per the existing chroma rule in the requirement.
- [ ] 5.4 Omit PID, start time, and mode from a row when absent instead of rendering an em dash that reads as a value.
- [ ] 5.5 Surface `degraded` as a non-blocking notice on the process view.
- [ ] 5.6 Update `src/projects.test-fixtures.ts` and `src/App.test.tsx` for the enlarged set and the new state.

## 6. Documentation

- [ ] 6.1 Update `README.md` where it describes the dashboard as a view of running processes.
- [ ] 6.2 Note in `docs/project.md` that a service reaches the dashboard once it has a port allocation, and that adding a service to `.project.yaml` without allocating leaves it invisible (D1 staleness window).

## 7. Migration

- [ ] 7.1 None. No persisted state changes; confirm no migration hook is added and record that in the change before archiving.

## 8. Final verification

- [ ] 8.1 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [ ] 8.2 `pnpm --dir dashboard-ui test` and `pnpm --dir dashboard-ui build`; confirm `dist/` still contains exactly the three files `vite.config.ts` asserts.
- [ ] 8.3 Manual: with a project stopped through `pm stop`, confirm its frontend card is present and reports a non-running state.
