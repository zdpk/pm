## ADDED Requirements

### Requirement: Orchestrator state paths use the active PM config directory

All orchestrator state names in this capability SHALL be resolved relative to
`<active-config-dir>`, the directory selected by PM's config resolver. An
explicit `PM_CONFIG_DIR` SHALL take precedence; otherwise the executable SHALL
use its existing platform default and distinguish the released `pm` state from
the `pmd` development state.

This notation documents existing path resolution and SHALL NOT cause a read-only
command to create, copy, or migrate state.

#### Scenario: Explicit config directory is authoritative

- **GIVEN** `PM_CONFIG_DIR` points to an isolated directory
- **WHEN** PM resolves `daemon.pid`, service registries, routes, or logs
- **THEN** each path is below that isolated directory
- **AND** no default `pm` or `pm-dev` directory is consulted

#### Scenario: Development daemon uses its existing default

- **GIVEN** `PM_CONFIG_DIR` is absent
- **WHEN** the `pmd` binary resolves orchestrator state
- **THEN** it uses the platform config root's `pm-dev` directory
- **AND** the current spec does not claim the literal path
  `~/.config/pm`

## MODIFIED Requirements

### Requirement: Daemon auto-spawn (gpg-agent pattern)

On any orchestrator-mode `pm run` invocation, the system SHALL detect whether
the daemon is alive via the PID file under `<active-config-dir>` and the
control-plane health check, and spawn it as a detached background process if
not. The daemon SHALL share the same PM executable through the hidden
`pm __daemon` subcommand. The CLI invocation that triggered the spawn SHALL
exit normally after registering routes, and the daemon SHALL persist
independently.

#### Scenario: Cold start spawns daemon

- **GIVEN** no PM daemon is running and
  `<active-config-dir>/daemon.pid` is absent or stale
- **WHEN** `pm run` is invoked in an orchestrator-enabled project
- **THEN** a detached `pm __daemon` process is spawned
- **AND** `<active-config-dir>/daemon.pid` is written with the new PID
- **AND** the CLI waits until the control plane responds to `/health` before
  exiting

#### Scenario: Warm start reuses daemon

- **GIVEN** a PM daemon is already running with a live PID and responsive
  `/health`
- **WHEN** `pm run` is invoked in an orchestrator-enabled project
- **THEN** no new daemon process is spawned
- **AND** routes are added under `<active-config-dir>`

#### Scenario: Stale PID file is recovered

- **GIVEN** `<active-config-dir>/daemon.pid` exists but the PID is dead and the
  control-plane port is free
- **WHEN** `pm run` is invoked
- **THEN** that PID file is overwritten and a new daemon is spawned

### Requirement: `pm logs` and `pm stop` commands

The system SHALL provide `pm logs [service] [project]` to tail per-service log
files stored at
`<active-config-dir>/logs/<workspace>_<project>_<service>.log`, and
`pm stop [service] [project]` to terminate one or all running services. With no
positional arguments, both commands SHALL operate on all services of the
current project.

#### Scenario: pm logs follows a single service

- **GIVEN** service `back` of project `work/api` is running and writing to its
  active-config log file
- **WHEN** the user runs `pm logs back`
- **THEN** the command tails the log file in follow mode
- **AND** displays new lines as they are appended

#### Scenario: pm stop without args stops all services in project

- **GIVEN** services `front` and `back` of `work/api` are running
- **WHEN** the user runs `pm stop` from inside the project
- **THEN** both services receive SIGTERM or the platform equivalent
- **AND** are removed from the active `routes.json`

#### Scenario: pm stop with service name

- **GIVEN** services `front` and `back` are running
- **WHEN** the user runs `pm stop front`
- **THEN** only `front` is terminated
- **AND** `back` continues running

### Requirement: Log file rotation

Each service log file at
`<active-config-dir>/logs/<workspace>_<project>_<service>.log` SHALL be rotated
when it exceeds 10 MiB. The system SHALL keep at most three rotated files
(`.log.1`, `.log.2`, `.log.3`) in addition to the current `.log` and SHALL
discard older rotations.

#### Scenario: Rotation triggers at size threshold

- **GIVEN** a service log file has reached 10 MiB
- **WHEN** the next write would exceed the threshold
- **THEN** the current file is renamed to `.log.1`, prior `.log.1` to
  `.log.2`, and prior `.log.2` to `.log.3`
- **AND** writes continue to a fresh `.log`

#### Scenario: Oldest rotation is discarded

- **GIVEN** `.log`, `.log.1`, `.log.2`, and `.log.3` exist for a service
- **WHEN** rotation triggers again
- **THEN** the previous `.log.3` is deleted before the new rotation

### Requirement: Next.js convention — pnpm and Turbopack

For Next.js services, the system SHALL use `pnpm` as the package manager and
Turbopack as the development bundler by convention. When the framework is
`nextjs` and the user has not provided a `dev_cmd`, the orchestrator SHALL
resolve the development command to `pnpm next dev --turbopack`. The bundled
Next.js config templates under `configs/ts/nextjs/` SHALL include an `.npmrc`
that enables `engine-strict=true` and `auto-install-peers=true`.

#### Scenario: Next.js default command uses pnpm and Turbopack

- **GIVEN** `.project.yaml` declares a `nextjs` service with no `dev_cmd`
- **WHEN** `pm run front` is invoked
- **THEN** the spawned command is `pnpm next dev --turbopack`

#### Scenario: User override is respected

- **GIVEN** a Next.js service declares `dev_cmd: "pnpm dev"`
- **WHEN** `pm run front` is invoked
- **THEN** the spawned command is `pnpm dev`
- **AND** it is not replaced by the framework default

#### Scenario: Project init writes the Next.js npmrc

- **GIVEN** the user runs `pm project init -l ts -f nextjs` in a fresh
  directory
- **WHEN** the command applies bundled Next.js config files
- **THEN** the project contains `.npmrc` with `engine-strict=true` and
  `auto-install-peers=true`

#### Scenario: Project init warns about a conflicting lockfile

- **GIVEN** a Next.js project contains `package-lock.json` or `yarn.lock`
- **WHEN** `pm project init -l ts -f nextjs` runs
- **THEN** stderr recommends explicit migration to pnpm
- **AND** the command does not delete the lockfile
