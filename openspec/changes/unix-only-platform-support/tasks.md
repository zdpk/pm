## 1. State the platform (`src/main.rs`)

- [x] 1.1 Add `#[cfg(not(unix))] compile_error!` at the crate root naming macOS and Linux, so an unsupported target fails once at build time instead of per command at run time (Scenario: an unsupported platform fails at build time).

## 2. Remove the fallbacks

- [x] 2.1 Delete every `#[cfg(not(unix))]` item: `process_start_token`, `pid_alive` (×3, in `foreground_processes`, `services`, and `proxy::daemon`), `create_symlink`, `configure_validation_process_group`, `terminate_validation_process_group`, `open_resolved_descendant`, `terminate`, `spawn_detached`, `proxy::run`, `proxy::run_daemon`, the orchestrator branch in `pm run`, and the `pm logs` / `pm stop` dispatch arms.
- [x] 2.2 Remove the `#[cfg(unix)]` guards those stubs paired with, including the `logs`, `orchestrator`, and `stop` module declarations in `src/commands/mod.rs`.
- [x] 2.3 Remove `PmError::LinkNotSupported` together with the `#[allow(dead_code)]` that was suppressing the warning about it (Scenario: no runtime platform fallbacks remain).
- [x] 2.4 Delete the now-empty "Windows / non-Unix stubs" section marker in `src/commands/proxy/mod.rs`, and collapse the bare block `pm run` was left holding.

## 3. Documentation

- [x] 3.1 State the supported platform once under Installation in `README.md`.
- [x] 3.2 Remove the per-command "Unix-only" qualifiers for `pm link` from `README.md`, `src/cli.rs`, `src/commands/link.rs`, and `src/path.rs`.
- [x] 3.3 Drop the description of the removed non-Unix containment fallback from `docs/project-planning.md`.
- [ ] 3.4 The `project-link` capability's purpose paragraph still calls symlink creation Unix-only. Left for `openspec archive` to apply together with the REMOVED requirement, matching how every other in-flight change in this repository leaves the baseline untouched until it lands.

## 4. Verification

- [x] 4.1 `cargo build`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` — 384 tests pass, which is the evidence for the claim that removing an always-true guard changes nothing (Scenario: supported behaviour is unchanged).
- [x] 4.2 Confirm the only remaining platform-conditional item in `src/` is the crate-root `compile_error!`.
- [x] 4.3 `openspec validate unix-only-platform-support --strict`.

## 5. Migration

- [x] 5.1 None. No file format, schema version, command, or flag changes, and no Windows release artefact ever existed.
