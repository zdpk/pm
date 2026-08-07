## ADDED Requirements

### Requirement: Configuration directory resolution

The system SHALL resolve its configuration directory identically on every
supported platform, and SHALL NOT branch on the operating system. PM supports
Unix only.

Resolution SHALL take the first of:

1. `PM_CONFIG_DIR`, tilde-expanded.
2. `$XDG_CONFIG_HOME/<name>`, when `XDG_CONFIG_HOME` is set to an absolute path.
3. `~/.config/<name>`.

`<name>` SHALL be `pm` for the `pm` binary and `pm-dev` for the `pmd` binary, so
a development build never shares state with a production one.

A relative `XDG_CONFIG_HOME` SHALL be ignored in favour of `~/.config`, as the
XDG base directory specification requires, because resolving it would make PM's
state depend on the directory PM was invoked from.

All PM state — `config.json`, `manifest.json`, `history.json`, `ports.json`,
`routes.json`, `services.json`, `foreground-processes.json`, `daemon.pid`,
`logs/`, `repo-specs/`, and `plugins/` — SHALL live under that single directory.

#### Scenario: the same path is used on every platform

- **WHEN** the configuration directory is resolved with no `PM_CONFIG_DIR` and no `XDG_CONFIG_HOME`
- **THEN** it is `~/.config/pm`
- **AND** the result does not depend on the host operating system

#### Scenario: an absolute XDG_CONFIG_HOME is honoured

- **GIVEN** `XDG_CONFIG_HOME` is `/elsewhere`
- **WHEN** the configuration directory is resolved
- **THEN** it is `/elsewhere/pm`

#### Scenario: a relative XDG_CONFIG_HOME is ignored

- **GIVEN** `XDG_CONFIG_HOME` is `relative/path`
- **WHEN** the configuration directory is resolved
- **THEN** it is `~/.config/pm`

#### Scenario: PM_CONFIG_DIR overrides everything

- **GIVEN** `PM_CONFIG_DIR` is set
- **AND** `XDG_CONFIG_HOME` is also set
- **WHEN** the configuration directory is resolved
- **THEN** it is the tilde-expanded `PM_CONFIG_DIR`

#### Scenario: the development binary is isolated

- **WHEN** the configuration directory is resolved for the `pmd` binary
- **THEN** it is `~/.config/pm-dev`

### Requirement: One-time migration from the pre-XDG location

When the configuration directory does not exist at its resolved location and a
directory exists at the location earlier builds used for the platform, the
system SHALL relocate it once, before any command reads state, and SHALL report
that it did.

The system SHALL move the directory rather than create an empty one, because
`manifest.json` is the authority for managed-project membership and an empty
directory would present as PM managing nothing.

The system SHALL repair the absolute paths recorded inside the directory that
pointed into the old location: the `log_path` of each service in
`services.json`, and `config_repo.cache_dir` in `config.json`. A recorded path
outside the migrated directory SHALL be left exactly as the user wrote it.

The system SHALL stop a running daemon before moving, because the daemon
resolves its state paths from that directory on every request. The daemon is not
restarted by the migration.

The system SHALL NOT migrate when any of the following holds, and SHALL make no
report in those cases:

- the resolved location already exists, because which of two directories is
  authoritative is not a decision the system can make silently;
- `PM_CONFIG_DIR` is set, because that is the user stating where state lives;
- the legacy location resolves to the same path as the current one, which is
  what already holds on Linux.

The system SHALL leave a note at the old location recording where the directory
went.

#### Scenario: the legacy directory is relocated with its contents

- **GIVEN** `~/Library/Application Support/pm` contains `config.json`, `manifest.json`, `services.json`, and `logs/`
- **AND** `~/.config/pm` does not exist
- **WHEN** any `pm` command runs
- **THEN** the directory and all of its contents are at `~/.config/pm`
- **AND** the command reports the move with both paths
- **AND** the command then proceeds normally

#### Scenario: recorded log paths are repaired

- **GIVEN** `services.json` records a `log_path` of `~/Library/Application Support/pm/logs/personal_blog_front.log`
- **WHEN** the migration runs
- **THEN** the recorded path is `~/.config/pm/logs/personal_blog_front.log`
- **AND** the number of repaired paths is reported

#### Scenario: a path outside the migrated directory is untouched

- **GIVEN** `services.json` records a `log_path` of `/var/log/pm/front.log`
- **WHEN** the migration runs
- **THEN** that recorded path is unchanged

#### Scenario: a running daemon is stopped before the move

- **GIVEN** a daemon is running and its PID file is in the legacy directory
- **WHEN** the migration runs
- **THEN** the daemon is sent a graceful shutdown and the migration waits for it to exit
- **AND** no stale PID file is left in the new location
- **AND** the report names the stopped PID

#### Scenario: migration runs at most once

- **GIVEN** the migration has already run
- **WHEN** any `pm` command runs again
- **THEN** nothing is moved and nothing is reported

#### Scenario: two existing directories are left alone

- **GIVEN** both `~/.config/pm` and the legacy directory exist
- **WHEN** any `pm` command runs
- **THEN** neither directory is modified
- **AND** nothing is reported

#### Scenario: an explicit override suppresses the migration

- **GIVEN** `PM_CONFIG_DIR` is set
- **AND** a legacy directory exists
- **WHEN** any `pm` command runs
- **THEN** nothing is moved

#### Scenario: the old location explains where the directory went

- **GIVEN** the migration has completed
- **WHEN** the user inspects the old location
- **THEN** a note there names the new path
