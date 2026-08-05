## ADDED Requirements

### Requirement: Port registry paths use the active PM config directory

All port registry names in this capability SHALL be resolved relative to
`<active-config-dir>`, the directory selected by PM's config resolver. An
explicit `PM_CONFIG_DIR` SHALL take precedence; otherwise the executable SHALL
use its existing platform and binary-specific default.

Path notation in this specification SHALL NOT require the literal directory
`~/.config/pm` on every platform or for `pmd`.

#### Scenario: Isolated config directory contains the port registry

- **GIVEN** `PM_CONFIG_DIR` points to a temporary isolated directory
- **WHEN** a `pm ports` command loads or explicitly writes port state
- **THEN** it uses `<active-config-dir>/ports.json`
- **AND** no default config directory is read or written

#### Scenario: Read-only path resolution does not create state

- **GIVEN** the active config directory does not exist
- **WHEN** a read-only diagnostic resolves the intended port registry path
- **THEN** path resolution alone creates no directory or file

## MODIFIED Requirements

### Requirement: Shared infrastructure ports

The system SHALL store a single global PostgreSQL port and a single global
Redis port in `PortsData.shared`. Defaults SHALL be
`postgres_port = 5432` and `redis_port = 6379`.

#### Scenario: Fresh ports registry contains shared defaults

- **GIVEN** `<active-config-dir>/ports.json` does not exist
- **WHEN** an explicitly state-initializing `pm ports` command loads the
  registry
- **THEN** the file is created with `version = 2`
- **AND** `shared = { postgres_port: 5432, redis_port: 6379 }`

#### Scenario: Shared ports survive project release

- **WHEN** the user runs `pm ports release my-project`
- **THEN** the project entry is removed
- **AND** `shared.postgres_port` and `shared.redis_port` retain their values

### Requirement: ports.json schema v2 with automatic migration

The system SHALL persist `<active-config-dir>/ports.json` with `version = 2`
and a `shared` field. On load, if the file has `version = 1` or omits
`version`, the system SHALL back up the original to
`<active-config-dir>/ports.json.bak.v1`, remove all per-project services whose
kind is `Database` or `Redis`, inject default shared values, set `version = 2`,
and save.

#### Scenario: v1 file is migrated on load

- **GIVEN** `<active-config-dir>/ports.json` has version 1 and a project with a
  database service
- **WHEN** a `pm ports` command loads it
- **THEN** `ports.json` is rewritten with version 2, no per-project database
  service, and shared defaults
- **AND** `<active-config-dir>/ports.json.bak.v1` preserves the original bytes

#### Scenario: v2 file loads without modification

- **GIVEN** `<active-config-dir>/ports.json` already has version 2
- **WHEN** a read-only `pm ports` command loads it
- **THEN** its bytes are unchanged
- **AND** no backup file is created
