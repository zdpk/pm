## 1. Read model (`src/commands/proxy/dashboard.rs`, `src/commands/proxy/list.rs`)

- [x] 1.1 Report `tailnet_urls` for tracked services regardless of liveness, for declared-but-never-started services, and through an in-progress operation; only the local `url` is withheld.
- [x] 1.2 Hoist the Serve cache to module scope and add `invalidate_tailnet_cache` for callers that change Serve.
- [x] 1.3 Keep `pm proxy list`'s URL column to running rows so a stopped row does not print an address nothing answers on.

## 2. Dashboard client (`dashboard-ui/src`)

- [x] 2.1 `detectViewer(hostname)` and a `Viewer` context provided by `ProcessesView`, defaulting to the page's own hostname (Requirement: Dashboard links depend on where the viewer is).
- [x] 2.2 `getNavigationTarget(app, viewer)` refuses the local route for a remote viewer (Scenario: a remote viewer is not handed a local route; Scenario: a local viewer keeps the local route).
- [x] 2.3 `getAccessNote` for the tooltip: link kind, the `pm tailscale serve` command for an unpublished app viewed remotely, and a stopped app's address (Scenario: a stopped app shows its Tailnet address without linking it).
- [x] 2.4 Tests for viewer detection, both viewers, and the stopped-with-mapping case; existing stopped-app test made explicit about having no mapping.
- [x] 2.5 Rebuild `dashboard-ui/dist` so the embedded assets carry the change.

## 3. Automatic publishing (`src/models.rs`, `src/commands/proxy/tailnet.rs`, `src/commands/orchestrator.rs`, `src/supervisor.rs`)

- [x] 3.1 `dev.tailscale_auto_serve: bool`, default `false`, on `DevConfig` (Scenario: off by default).
- [x] 3.2 Extract the publish core into `Publisher` so `pm tailscale serve` and `pm run` choose ports by one rule; `ensure_published(port)` as the `pm run` entry point; invalidate the daemon cache after every Serve change.
- [x] 3.3 After route publication in `spawn_service`, publish frontends when configured and return a note; `spawn_service` returns `Option<String>` (Scenario: a frontend is published on start).
- [x] 3.4 Append the note to the supervisor's per-service message; a publish failure is a note, not an error (Scenario: publishing failure does not fail the run).
- [x] 3.5 Hermetic tests for `Publisher::publish` on the no-CLI paths: an existing mapping is returned unchanged, a taken pinned port is refused naming its owner.

## 4. Dev-origin warning (`src/commands/dev_origins.rs`, `src/commands/run.rs`)

- [x] 4.1 Locate the config: service dir, then sole config, then the launch script's named directory (Scenario: a config reached through a launch script is found).
- [x] 4.2 Evaluate string literals against the canonical route hostname and `dev.dashboard_hosts`, honouring `*.suffix` wildcards (Scenario: wildcards and literals elsewhere in the file satisfy the check).
- [x] 4.3 Warn from `pm run` before submitting; never modify the file (Scenario: a config that allows only loopback is warned about).
- [x] 4.4 Tests: undeclared, exact, hoisted literal, wildcard, partial, and config location.

## 5. Documentation

- [x] 5.1 README: viewer rule and stopped-app tooltip, `tailscale_auto_serve` with its output line, the dev-origin warning and how the config is located.

## 6. Migration

- [x] 6.1 None persisted. `config.json` gains an optional key; `GET /api/dashboard` keeps `schema_version: 2` and the `tailnet_urls` shape.

## 7. Final verification

- [x] 7.1 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; `pnpm --dir dashboard-ui test`, `lint`, `build`.
- [x] 7.2 Manual on the real tailnet: install, restart the daemon, `pm run databank` prints the addresses, the dashboard opened through the Tailnet host shows no `*.localhost` links, `pm run web ecotable` warns until the config is fixed.
- [x] 7.3 `openspec validate tailnet-remote-access --strict`.
