## Why

PM's specs and documentation already say where its configuration lives. Six
places say `~/.config/pm`, three of them in normative requirement text:

| location | text |
|---|---|
| `specs/local-port-management/spec.md:27,56,59,65` | `~/.config/pm/ports.json` |
| `specs/local-dev-orchestrator/spec.md:193` | `~/.config/pm/daemon.pid` is written with the new PID |
| `specs/local-dev-orchestrator/spec.md:454,475` | `~/.config/pm/logs/<workspace>_<project>_<service>.log` |
| `README.md:189,238`, `docs/project.md:262` | `~/.config/pm/repo-specs/`, `~/.config/pm/ports.json` |

On macOS none of it is true. `config_dir()` returns `dirs::config_dir()`, which
on macOS is `~/Library/Application Support`, so the real paths are
`~/Library/Application Support/pm/ports.json` and so on. The requirement text
was never wrong on Linux and has been wrong on macOS since it was written.

This is not only a documentation defect. `README.md:70` instructs:

```bash
mkdir -p ~/.config/pm/plugins/commands/skills
cp plugins/commands/skills/plugin.toml ~/.config/pm/plugins/commands/skills/
```

`plugin.rs:107` resolves the plugin directory as `config_dir().join("plugins")`.
On macOS those are different directories, so a user who follows the documented
procedure installs a plugin PM will never load, with no error to explain it.

The convention itself is also wrong for what PM is. `~/Library/Application
Support` is Apple's location for GUI application bundle data. PM is a developer
CLI, and the developer CLIs it sits beside on macOS — `git`, `gh`, `nvim`,
`starship`, `atuin`, `helix` — all use `~/.config`. A machine-local path that
differs per platform also works against `machine-scoped-projects`, which is
making cross-machine consistency a first-class concern, and `Application
Support` contains a space that every script, Makefile, and documentation snippet
has to quote around.

## What Changes

Resolve the configuration directory to `~/.config/pm` on every supported
platform, and move an existing legacy directory there once.

- `config_dir()` SHALL resolve `PM_CONFIG_DIR`, then `XDG_CONFIG_HOME`, then
  `~/.config`, and SHALL NOT branch on platform. `dirs::config_dir()` is
  dropped.
- A relative `XDG_CONFIG_HOME` SHALL be ignored, as the XDG base directory
  specification requires. Honouring it would make PM's state depend on the
  directory it was invoked from.
- The first run of a build carrying this change SHALL relocate the legacy
  directory to the new location, exactly once, and report that it did.
- The migration SHALL repair the absolute paths recorded inside the directory:
  the per-service `log_path` in `services.json` and `config_repo.cache_dir` in
  `config.json`.
- The migration SHALL stop the daemon before moving, because the daemon
  resolves its own paths from that directory on every request.
- The migration SHALL NOT run when the new location already exists, when
  `PM_CONFIG_DIR` is set, or when the legacy location resolves to the new one —
  which is what already happens on Linux, making this a no-op there.
- Windows is not supported. The platform branch is removed rather than
  redirected.

Current behaviour, for contrast: the location is whatever `dirs` chose for the
platform, and the specs describe only the Linux outcome.

## Non-Goals

- **No XDG state/data split.** A strict reading would separate `config.json`
  from `routes.json`, `services.json`, `daemon.pid`, and `logs/` into
  `~/.local/state/pm`. This change deliberately keeps one directory: the split
  buys no backup or lifecycle difference when both trees are under `$HOME`, it
  forks twelve path functions across two roots, and it makes `PM_CONFIG_DIR`
  ambiguous about which root it overrides. `gh` and `atuin` are also
  single-directory.
- **No merge of two existing directories.** If both locations exist, PM cannot
  know which is authoritative and does not guess.
- **No removal of the existing Windows stubs.** PM being Unix-only is stated
  here because it is why this resolver has no platform branch; auditing every
  `#[cfg(not(unix))]` in the tree is `unix-only-platform-support`.
- No change to any file format, schema version, or on-disk layout inside the
  directory.

## Affected Capabilities

- `config-location` — **added**. No capability owned "where PM keeps its
  state", which is how the drift went unnoticed: each spec named the path in
  passing and none of them was responsible for it. This change gives it an
  owner.
- `local-dev-orchestrator`, `local-port-management` — their existing
  `~/.config/pm/...` references become true on macOS. No requirement of either
  changes, so neither carries a delta; they are named because their normative
  text depends on the new capability.

## Source-of-Truth and Compatibility Boundaries

- **`PM_CONFIG_DIR` remains the final authority.** It wins over
  `XDG_CONFIG_HOME` and suppresses the migration, because an explicit override
  is the user stating where state lives; relocating something else on top of it
  would be surprising.
- **The directory is relocated, not recreated.** `manifest.json` is the
  authority for managed-project membership, so changing the path without moving
  the files would present as "PM manages nothing" — a silent data loss whose
  cause is invisible to the user.
- **Absolute paths recorded inside the directory are part of its contract.**
  `services.json.log_path` points at a file in `logs/`, and a running service
  holds an open descriptor on it. `rename` preserves the inode, so the process
  keeps writing to the same file; only the recorded string needs repair.
- **No file format changes**, so no schema version moves and a downgrade to an
  earlier build reads the moved files correctly — from the new path, if pointed
  there with `PM_CONFIG_DIR`.
- **A breadcrumb is left at the old location** so the directory's disappearance
  is explainable at the place someone would look for it.
