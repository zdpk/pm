## 1. Configuration and read model (`src/models.rs`, `src/commands/proxy/dashboard.rs`)

- [x] 1.1 `dev.dashboard_lifecycle_controls: bool`, default `false`, on `DevConfig` (Scenario: off means absent).
- [x] 1.2 `DashboardSnapshot.lifecycle_controls`, read from config per request and omitted when false; `DashboardApp.error` from the service record or the ledger, omitted unless failed.

## 2. Endpoint (`src/commands/proxy/lifecycle.rs`, `src/commands/proxy/reverse.rs`, `src/supervisor.rs`)

- [x] 2.1 Split `supervisor::submit` into `submit_to_socket` so the daemon can submit to itself through the same admission.
- [x] 2.2 Route `POST /api/lifecycle` on dashboard hosts; 405 for other methods.
- [x] 2.3 Guard: JSON content type, `x-pm-dashboard: lifecycle`, `Origin` host equal to the request host, `Sec-Fetch-Site` same-origin or none (Scenario: a cross-site page cannot forge the request).
- [x] 2.4 404 while the setting is off; 400 for oversized, non-JSON, or malformed bodies; 404 for unknown projects and services (Scenario: an unknown service is refused before submission).
- [x] 2.5 Submit detached with the daemon's environment and answer 202; log the outcome (Scenario: the embedded client stops a service).
- [x] 2.6 Tests: guard acceptance and each refusal, body parsing and identifier bounds, origin comparison.

## 3. Client (`dashboard-ui/src`)

- [x] 3.1 Parse `lifecycle_controls` and `error`; `requestLifecycle` with the client header; `isProcessTransitioning`.
- [x] 3.2 `LifecycleMenu` beside the card with service and project items, busy state, Escape and outside-click closing; blur the trigger so polling resumes.
- [x] 3.3 `ProcessesView` owns pending state, posts, refreshes at once and after 1.5 s, and shows a refusal as an alert; tooltip shows `error`.
- [x] 3.4 Styles for the trigger and menu on aster tokens.
- [x] 3.5 Tests: hidden without the flag, stop posts and refreshes, project-wide run, refusal alert, busy and error display.
- [x] 3.6 Rebuild `dashboard-ui/dist`.

## 4. Documentation

- [x] 4.1 README: the setting, what the menu does, the trust boundary and the request checks; soften the read-only sentence.

## 5. Migration

- [x] 5.1 None persisted. Optional config key; `schema_version` stays 2 with two optional fields.

## 6. Final verification

- [x] 6.1 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `pnpm --dir dashboard-ui test`, `lint`, `build`.
- [x] 6.2 Manual against the running daemon: a client-shaped POST stops and starts a real service and the snapshot follows; a form-shaped POST and a foreign-origin POST get 403; an unknown service gets 404.
- [x] 6.3 `openspec validate dashboard-lifecycle-controls --strict`.
