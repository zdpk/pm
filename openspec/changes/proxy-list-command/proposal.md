## Why

The process view exists in one place only: a browser page served by the daemon.
Everything else about running services is a terminal command — `pm run` starts
them, `pm logs` tails them, `pm stop` ends them — and the one question that sits
between those three, *which of my applications is up and where do I reach it*,
requires leaving the terminal.

`pm proxy status` does not answer it. It reports the daemon's own vitals — PID,
uptime, ports, and a route **count**:

```text
✓ daemon running (pid 61974)
  uptime:       1s
  routes:       11
```

Eleven routes. Not which eleven, not whether their processes are alive, not
which URL to open. The data to answer all three is already joined for the
dashboard by `build_snapshot_with_extras`; it is simply not reachable from a
shell.

The gap is worst exactly when the browser is least available. If the daemon is
down, the dashboard cannot be served at all — and "the daemon is down" is a
moment when the user most needs to know what PM still manages. A terminal view
that reads the state files directly keeps answering; only its URLs depend on the
daemon.

## What Changes

Add `pm proxy list` (alias `pm proxy ls`), printing the process view as a table.

- The command SHALL project the same joined snapshot the dashboard serves,
  built from the same declaration-plus-runtime join, so the two surfaces cannot
  disagree about what exists or what is running.
- It SHALL read `ports.json`, `services.json`, `foreground-processes.json`,
  `manifest.json`, and `routes.json` directly rather than through the daemon,
  and SHALL succeed while the daemon is down.
- Default output SHALL be the running apps. `--all` / `-a` SHALL add the
  services that are declared and stopped or never started.
- A row SHALL report its qualified name, kind, PID, upstream port, status, and
  the URL to open — preferring a Tailnet address exactly as the dashboard's
  cards do, so the two surfaces name the same reachable URL.
- A row that is not running SHALL report no PID, even when its stale record
  holds one.
- The command SHALL NOT write any state file.

Current behaviour, for contrast: the only way to see this is to open a browser
against a daemon that must already be running.

## Non-Goals

- **No start or stop control.** `pm proxy list` reads. `pm run` and `pm stop`
  own the lifecycle and keep owning it.
- **No new JSON contract.** `GET /api/dashboard` remains the machine-readable
  surface; adding a second one would create two schemas to keep in step. A
  `--json` flag can be proposed later if a caller needs it.
- **No new state, file, or field.** Every input already exists on disk.
- No change to the dashboard, its schema, or `pm proxy status`.

## Affected Capabilities

- `local-dev-orchestrator` — **modified**. The daemon control-plane requirement
  gains a terminal projection of the process view. The dashboard requirement is
  untouched; this change consumes the same join rather than altering it.
- `local-port-management` — read-only consumer, unchanged. `ports.json` is
  already a required dashboard input; the CLI adds a second reader of the same
  read-only accessor and no new access pattern.

## Source-of-Truth and Compatibility Boundaries

- **No new authority.** `ports.json` stays the declaration source and
  `services.json` / `foreground-processes.json` stay runtime observation. The
  table is a rendering of the existing derived read model, not a third view of
  the underlying files.
- **The read-only prohibition extends to the CLI.** `pm proxy list` MUST NOT
  allocate, repair, or normalize anything it reads. The same accessor the
  dashboard uses is what enforces it.
- **The daemon is not a dependency.** The snapshot is built in-process, so the
  command's correctness does not depend on the control plane being reachable.
  Its URL column does, and that is stated in the output rather than assumed.
- **`GET /api/dashboard` is unchanged.** Its schema version does not move; this
  change adds no field and removes none.
- The shared snapshot builder is refactored so both callers use it. The
  daemon's behaviour, including its degradation and error responses, is
  preserved exactly.
