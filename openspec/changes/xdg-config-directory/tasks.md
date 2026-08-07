## 1. Resolution (`src/config.rs`)

- [x] 1.1 Replace `dirs::config_dir()` with a platform-independent resolution of `PM_CONFIG_DIR` → absolute `XDG_CONFIG_HOME` → `~/.config`, joined with the binary-specific directory name.
- [x] 1.2 Extract the precedence into a pure `resolve_config_dir(xdg, home, name)` so it can be tested without mutating the process environment that every other test shares through `TestEnv`.
- [x] 1.3 Ignore a relative `XDG_CONFIG_HOME`, per the XDG base directory specification (Scenario: a relative XDG_CONFIG_HOME is ignored).
- [x] 1.4 Add `legacy_config_dir()` returning what `dirs::config_dir()` would have chosen, so the migration has something to key on and is inherently a no-op where the two agree.

## 2. Migration (`src/config_migration.rs`, `src/main.rs`)

- [x] 2.1 Relocate the legacy directory when, and only when, the resolved location is absent, the legacy one is a directory, the two differ, and `PM_CONFIG_DIR` is unset (Scenarios: migration runs at most once; two existing directories are left alone; an explicit override suppresses the migration).
- [x] 2.2 Stop a running daemon by reading the legacy PID file directly, since the path helpers already resolve to the new location, and wait for it to exit (Scenario: a running daemon is stopped before the move).
- [x] 2.3 Move with `fs::rename` after creating the parent, and on failure report both paths and the manual command rather than leaving a half-moved state.
- [x] 2.4 Delete any `daemon.pid` that travelled with the move, so a dead daemon is not reported as alive.
- [x] 2.5 Rewrite each `services.json` `log_path` that pointed into the old directory, leaving paths outside it untouched (Scenarios: recorded log paths are repaired; a path outside the migrated directory is untouched).
- [x] 2.6 Rewrite `config_repo.cache_dir` under the same rule, tolerating an unreadable `config.json` rather than stranding the move.
- [x] 2.7 Leave a note at the old location naming the new path (Scenario: the old location explains where the directory went).
- [x] 2.8 Run the migration in `main` after argument parsing and before dispatch, and report the move on stderr so it does not contaminate command output.

## 3. Tests

- [x] 3.1 Resolution: XDG default, absolute `XDG_CONFIG_HOME`, relative `XDG_CONFIG_HOME` ignored, `pmd` isolation, and an explicit assertion that no resolved path contains `Application Support`.
- [x] 3.2 Path rebasing: inside the moved directory, outside it, the directory itself, and a sibling sharing a textual prefix (`pm-dev` must not be dragged along by a migration of `pm`).
- [ ] 3.3 End-to-end migration test with a temporary `HOME`. Verified manually against a sandbox `HOME` covering the move, log-path and cache-dir repair, PID-file removal, the breadcrumb, idempotence, the both-exist skip, and the `PM_CONFIG_DIR` skip. Not yet automated: `TestEnv` isolates through `PM_CONFIG_DIR`, which is exactly the condition that suppresses migration, so this needs a second harness that overrides `HOME` instead.

## 4. Documentation

- [x] 4.1 Replace the per-platform configuration table in `README.md` with the single XDG location and state that PM is Unix-only.
- [x] 4.2 Document `XDG_CONFIG_HOME` alongside `PM_CONFIG_DIR`, including that a relative value is ignored.
- [x] 4.3 Add a migration section covering what moves, what is repaired, the daemon stop, and the two skip conditions.
- [x] 4.4 Confirm the existing `~/.config/pm/...` references in `README.md`, `docs/project.md`, and both affected specs are now correct on macOS rather than editing them.

## 5. Migration safety

- [x] 5.1 No file format changes and no schema version moves; confirm no migration hook is added to any registry.
- [ ] 5.2 Deliberately not run against the maintainer's real configuration directory. The installed `pm` on that machine is an older build that still resolves the legacy path, so migrating before installing this build would leave the shipped binary reading a directory that no longer holds state.

## 6. Final verification

- [x] 6.1 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- [x] 6.2 `openspec validate xdg-config-directory --strict`.
