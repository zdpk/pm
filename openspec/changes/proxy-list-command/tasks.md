## 1. Share the snapshot builder (`src/commands/proxy/dashboard.rs`)

- [x] 1.1 Extract the registry loading out of the async `response` handler into a blocking `collect_snapshot(routes, proxy_port, log_prefix)` that returns the built snapshot, keeping `services.json` the only fatal input and every other read degrading as before.
- [x] 1.2 Call it from `response` inside `spawn_blocking`, preserving the existing 500 for a failed service-registry read and the existing `degraded` flag for an unreadable `ports.json`.
- [x] 1.3 Tag the degradation warnings with the calling surface so daemon logs keep their `pm-daemon:` prefix and CLI warnings do not claim to come from the daemon.
- [x] 1.4 Widen `DashboardApp`, `DashboardSnapshot`, `AppStatus`, `AppLifecycle`, and `ProcessMode` to `pub(super)` so the sibling CLI module can project them, and no further.

## 2. Command surface (`src/cli.rs`, `src/commands/proxy/mod.rs`)

- [x] 2.1 Add `ProxyCommand::List { all }` with the `ls` visible alias and the `-a` short form, matching the existing subcommand conventions.
- [x] 2.2 Dispatch it to the new module; the non-Unix stub already rejects the whole `proxy` command group and needs no change.

## 3. Listing (`src/commands/proxy/list.rs`)

- [x] 3.1 Build the snapshot in process from the state files so the command answers while the daemon is down (Scenario: the listing works while the daemon is stopped).
- [x] 3.2 Filter to running processes by default and to everything under `--all`, keeping a running process with a broken route visible (Scenario: a running process with a broken route is not hidden).
- [x] 3.3 Render the qualified name, kind, PID, port, status, and URL, with a foreground process reporting its mode as its kind and every absent value rendered as a placeholder.
- [x] 3.4 Prefer a Tailnet address over the local hostname URL, matching the dashboard card rule (Scenario: a Tailnet mapping is preferred over the local hostname).
- [x] 3.5 Suppress the PID of a row that is not running (Scenario: a stale record does not print a reusable PID).
- [x] 3.6 Sort by qualified name so a project's services stay adjacent and the order is deterministic.
- [x] 3.7 Print the running count, the hidden count with the `--all` hint, the empty state, the degraded notice, and the daemon-not-running notice.
- [x] 3.8 Colour status by state only, leaving the identifying columns uncoloured; pad before colouring so escapes stay outside the width calculation.

## 4. Tests

- [x] 4.1 Filtering: default hides stopped and never-started, `--all` includes both, and a broken route stays visible in both.
- [x] 4.2 URL preference: Tailnet over local, local when no mapping exists, placeholder when neither exists.
- [x] 4.3 PID: printed while running, suppressed for a stale record, placeholder when the record has none.
- [x] 4.4 Kind: foreground mode reports `foreground`, an undeclared background process reports `unknown`.
- [x] 4.5 Counts partition every app by lifecycle; column widths never shrink below their header.
- [x] 4.6 Deterministic ordering by qualified name.
- [ ] 4.7 Assert that a `pm proxy list --all` run leaves all five state files byte-identical (Scenario: listing does not mutate PM state). Verified manually; not yet a test, because the read path resolves the real config directory and no fixture harness for it exists in this crate yet.

## 5. Documentation

- [x] 5.1 Add `pm proxy list` to the README daemon command block and document the table, the `--all` flag, the daemon-down behaviour, and the suppressed stale PID.
- [x] 5.2 Record that `dev.dashboard_hosts` is read only at daemon start, so editing it requires a daemon restart — the failure it causes is the `No pm route for hostname` 404 this change's users will hit first.

## 6. Migration

- [x] 6.1 None. No persisted state changes and no schema moves; `GET /api/dashboard` keeps `schema_version: 2`.

## 7. Final verification

- [x] 7.1 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [x] 7.2 Manual: `pm proxy list` and `pm proxy list --all` against real state, with the daemon both running and stopped; confirm `GET /api/dashboard` still returns `schema_version: 2` after the builder refactor.
- [x] 7.3 `openspec validate proxy-list-command --strict`.
