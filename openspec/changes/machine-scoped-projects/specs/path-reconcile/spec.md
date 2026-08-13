## ADDED Requirements

### Requirement: Reconcile classification excludes projects assigned to other machines

Classification SHALL determine machine ownership before any other rule runs. A
project whose recorded membership is non-empty and does not include the
current machine SHALL be classified as `elsewhere` and SHALL NEVER appear as
an orphan, a restore candidate, a prune candidate, or a conflict. A project
that is unscoped or assigned to the current machine SHALL be classified
exactly as it is today. `pm check` SHALL report `elsewhere` entries with the
owning machine alias and SHALL NOT count them as drift.

#### Scenario: A project owned by another machine is not an orphan
- **GIVEN** project `c` assigned only to machine `server`, whose directory does not exist on the current machine
- **WHEN** the user runs `pm check` on `laptop`
- **THEN** `c` is reported with an `elsewhere` status naming `server`
- **AND** `c` is not reported as `missing-restorable` or `missing-unrestorable`

#### Scenario: Machine ownership is evaluated before drift rules
- **GIVEN** project `c` assigned only to `server` with a recorded remote
- **WHEN** classification runs on `laptop`
- **THEN** `c` is present in the `elsewhere` set
- **AND** `c` is absent from the orphan, restore, prune, and conflict sets

#### Scenario: Unscoped and locally assigned projects classify as before
- **GIVEN** project `web` with no recorded membership and project `a` assigned to the current machine, both with missing directories and recorded remotes
- **WHEN** the user runs `pm check`
- **THEN** both are reported as `missing-restorable` exactly as before machine scoping existed

#### Scenario: `elsewhere` reporting is read-only
- **WHEN** `pm check` reports any `elsewhere` entry
- **THEN** neither the manifest nor the filesystem is modified

### Requirement: A directory whose ownership was revoked elsewhere is never auto-removed

When a project's membership no longer includes the current machine but its
directory still exists locally, `pm check` SHALL report the directory as
locally present without ownership, and `pm sync` SHALL NOT delete, move, or
modify it under any flag combination. Removing it SHALL require a deliberate
user action.

#### Scenario: Revoked ownership leaves the working copy intact
- **GIVEN** project `a` whose membership was changed on another machine to exclude this one, whose directory still exists at `<base_root>/work/a`
- **WHEN** the user runs `pm sync --adopt --prune --yes`
- **THEN** the directory at `<base_root>/work/a` is not deleted or moved
- **AND** the condition is reported to the user

## MODIFIED Requirements

### Requirement: `pm sync --adopt` registers untracked git directories

When invoked with `--adopt`, `pm sync` SHALL offer to register each untracked git directory discovered by the scan. The system SHALL infer the project name, dir, and workspace from the directory location; derive the remote from `origin` if present; and require explicit confirmation per item (or `--yes`) before mutating the manifest. An adopted project SHALL be assigned to the current machine, because the directory it was inferred from exists here. `pm sync --adopt` SHALL refuse to run on a machine that is not registered.

#### Scenario: Adopt registers an untracked git directory after confirmation
- **GIVEN** an untracked git directory at `<base_root>/acme/web` with origin `https://example.com/acme/web.git`
- **WHEN** the user runs `pm sync --adopt` in a TTY and answers `y` for the entry
- **THEN** the manifest gains a project named `web` in workspace `acme` with `dir = "web"` and `remote = "https://example.com/acme/web.git"`
- **AND** the project is assigned to the current machine
- **AND** the working copy on disk is unchanged

#### Scenario: Adopt skips entries with name collisions
- **GIVEN** the manifest already contains a project named `web` in any workspace, and an untracked git directory at `<base_root>/labs/web`
- **WHEN** the user runs `pm sync --adopt`
- **THEN** the labs/web entry is reported as a collision and skipped
- **AND** the manifest is unchanged for that entry

#### Scenario: A collision with a project owned by another machine is still a collision
- **GIVEN** the manifest contains project `web` assigned only to `server`, and an untracked git directory at `<base_root>/acme/web` on `laptop`
- **WHEN** the user runs `pm sync --adopt`
- **THEN** the entry is reported as a collision and skipped
- **AND** the existing `web` entry and its membership are unchanged

#### Scenario: Adopt skips entries whose inferred name is not a valid project name
- **GIVEN** an untracked git directory at `<base_root>/acme/1bad` whose name fails the project-name regex
- **WHEN** the user runs `pm sync --adopt`
- **THEN** the entry is reported with the violated rule and skipped
- **AND** the manifest is unchanged for that entry

#### Scenario: Adopt skips entries whose parent workspace is not in the manifest
- **GIVEN** a git directory at `<base_root>/strangers/web` where `strangers` is not a workspace in the manifest
- **WHEN** the user runs `pm sync --adopt`
- **THEN** the entry is reported with a missing-workspace warning and skipped
- **AND** the manifest is unchanged

#### Scenario: Adopt is refused on an unregistered machine
- **GIVEN** a machine whose identifier is missing from the manifest registry
- **WHEN** the user runs `pm sync --adopt --yes`
- **THEN** the command fails stating the machine is not registered
- **AND** the manifest is unchanged

### Requirement: `pm sync --prune` removes orphan manifest entries with history

When invoked with `--prune`, `pm sync` SHALL offer to remove each manifest entry whose project directory is missing on disk **and** which is unscoped or assigned to the current machine. A project assigned to other machines SHALL NEVER be offered for pruning, listed in a prune plan, or removed, regardless of `--yes` or `--dry-run`. Each removal SHALL require explicit confirmation per item (or `--yes`) and SHALL append a snapshot of the removed project to `history.json` as `HistoryAction::Unregistered`. `pm sync --prune` SHALL refuse to run on a machine that is not registered.

#### Scenario: Prune removes an orphan and records history
- **GIVEN** a manifest project `web` in workspace `acme` whose directory `<base_root>/acme/web` does not exist
- **WHEN** the user runs `pm sync --prune` in a TTY and answers `y`
- **THEN** the project is removed from the manifest
- **AND** `history.json` records the project with action `Unregistered`

#### Scenario: Prune never offers a project owned by another machine
- **GIVEN** project `c` assigned only to `server`, whose directory does not exist on `laptop`
- **WHEN** the user runs `pm sync --prune --yes` on `laptop`
- **THEN** `c` is not removed from the manifest
- **AND** no confirmation is requested for `c`

#### Scenario: A dry-run prune plan excludes foreign projects
- **GIVEN** the same manifest
- **WHEN** the user runs `pm sync --prune --dry-run`
- **THEN** the printed plan does not list `c`

#### Scenario: Prune confirms each entry independently
- **GIVEN** two orphan projects `web` and `api`
- **WHEN** the user runs `pm sync --prune` and answers `y` for `web` and `n` for `api`
- **THEN** `web` is removed and recorded in history; `api` remains in the manifest

#### Scenario: Prune is the only path that removes orphans
- **GIVEN** any orphan project (no remote or with remote)
- **WHEN** the user runs `pm sync` (no flags) or `pm sync --adopt`
- **THEN** the orphan is not removed from the manifest

#### Scenario: Prune is refused on an unregistered machine
- **GIVEN** a machine whose identifier is missing from the manifest registry, and an orphan project
- **WHEN** the user runs `pm sync --prune --yes`
- **THEN** the command fails stating the machine is not registered
- **AND** no manifest entry is removed

### Requirement: Default `pm sync` behavior is unchanged

When invoked without `--adopt`, `--prune`, or `--remotes`, `pm sync` SHALL restore missing manifest entries that carry a remote **and** are unscoped or assigned to the current machine, and SHALL leave everything else alone. A project assigned to other machines SHALL NEVER be cloned by `pm sync`. For a manifest in which no project records machine membership, behavior SHALL be identical to that of the previous schema version. Adopt, prune, and remote metadata synchronization SHALL remain opt-in.

#### Scenario: Plain `pm sync` only restores; never adopts or prunes
- **GIVEN** untracked git directories and orphan manifest entries both exist
- **WHEN** the user runs `pm sync` with no flags
- **THEN** missing entries with a remote are cloned as before
- **AND** untracked directories are neither adopted nor reported as errors
- **AND** orphan entries (with or without remote) are not removed

#### Scenario: Sync does not clone projects owned by other machines
- **GIVEN** project `a` assigned to the current machine and project `c` assigned only to `server`, both missing locally and both carrying a remote
- **WHEN** the user runs `pm sync`
- **THEN** `a` is cloned
- **AND** `c` is not cloned

#### Scenario: An unscoped manifest syncs exactly as before
- **GIVEN** a manifest in which no project records machine membership
- **WHEN** the user runs `pm sync`
- **THEN** every missing entry carrying a remote is restored, matching the previous schema version's behavior

#### Scenario: Restore remains available before registration
- **GIVEN** a fresh machine holding a copied manifest and carrying no machine identifier
- **WHEN** the user runs `pm sync`
- **THEN** missing entries carrying a remote are restored
- **AND** a warning names `pm machine init` as the fix
