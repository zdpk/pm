## 1. Tailscale CLI helpers (`src/tailscale.rs`)

- [x] 1.1 Add `off_args` and `apply_off` mirroring `serve_args` / `apply_serve`, using the `tailscale serve --https=<port> off` form the CLI itself prints after a `--bg` publish.
- [x] 1.2 Generalise the CLI runner to try every known install location and to surface the CLI's own error line, minus the version-skew warning it prints on every call.
- [x] 1.3 Expose `query_status`, `apply_serve`, `ServeStatus::hostname`, `ServeMapping::url`, and `hostname_from_authority` so the command module derives every address from Serve rather than guessing it.

## 2. Command surface (`src/cli.rs`, `src/main.rs`, `src/commands/proxy/mod.rs`)

- [x] 2.1 Add `Commands::Tailscale(TailscaleCommand)` with `Serve { service, project, https }`, `Unserve { service, project }`, and `List { all }` (alias `ls`), following the `[service] [project]` grammar of `pm stop`.
- [x] 2.2 Dispatch to `commands::proxy::tailnet`, kept beside the dashboard so it reuses the snapshot builder and the read-only `ports.json` loader without widening them beyond the module.

## 3. Publishing (`src/commands/proxy/tailnet.rs`)

- [x] 3.1 Resolve the target: explicit project, lone token as project then service, `@workspace/project`, or current project; validate the service against `ports.json` (Requirement: `pm tailscale serve`).
- [x] 3.2 Select every frontend when no service is named, any kind when one is (Scenario: a backend is published only by name).
- [x] 3.3 Choose the lowest free `N443` from 8443, skipping ports Serve publishes on and ports PM has allocated (Scenario: allocated ports are not used as HTTPS ports).
- [x] 3.4 Leave an already proxied upstream alone and print its existing address (Scenario: an already published service is left alone).
- [x] 3.5 Reject `--https` with several services, and reject a port Serve already publishes on, naming its upstream and PM owner (Scenario: `--https` collides with an existing handler).
- [x] 3.6 Print each address, deriving the hostname from Serve status and re-querying after the first publish on a machine that had none, and note when the service is not running.

## 4. Removing and listing

- [x] 4.1 `unserve` removes every handler proxying the service's upstream, or every declared service's, and reports a not-served service without failing (Scenarios under `pm tailscale unserve`).
- [x] 4.2 `list` joins handlers to `ports.json` owners with the `pm proxy list` status, labels the dashboard and unknown upstreams, orders by HTTPS port, and appends unpublished frontends under `--all` (Scenarios under `pm tailscale list`).

## 5. Tests

- [x] 5.1 `off_args`, `hostname_from_authority`, `ServeMapping::url`, and `ServeStatus::hostname` in `src/tailscale.rs`.
- [x] 5.2 Service selection for serve and unserve, `N443` allocation and exhaustion, allocated-port collection including shared infra, port ownership description, URL formatting, and dashboard/unknown row labelling in `src/commands/proxy/tailnet.rs`.
- [ ] 5.3 End-to-end against a fake `tailscale` on `PATH`. Not done: the runner resolves the real CLI locations and the crate has no PATH-injection harness yet; verified manually instead (7.2).

## 6. Documentation

- [x] 6.1 Document `pm tailscale serve|unserve|list` in the README tailnet section, including the `N443` rule, the frontend default, the running-only dashboard rule, and that Serve's config is the only record.

## 7. Final verification

- [x] 7.1 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [x] 7.2 Manual: `pm tailscale list` and `--all` against real state; `pm tailscale serve` and `unserve` on a real project, confirming `tailscale serve status` before and after and that the dashboard picks the address up once the service runs.
- [x] 7.3 `openspec validate tailscale-serve-command --strict`.
