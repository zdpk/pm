## RENAMED Requirements

- FROM: `### Requirement: Manifest schema version is bumped to v4`
- TO: `### Requirement: Manifest schema version is bumped to v5`

## MODIFIED Requirements

### Requirement: Manifest schema version is bumped to v5

The manifest schema version SHALL be `5` for manifests that carry the machine registry and per-project machine membership. A manifest at version `4` SHALL be migrated in place: the system SHALL write a one-time backup beside the manifest before its first migration, register the current machine, move any project-level link target into that machine's membership entry, leave every other project's membership empty, bump the version, and report the migration on stderr. Manifests at version `3` or below SHALL continue to be rejected at load time with a clear incompatibility error and no automatic migration. No downgrade path is provided; the backup is the documented recovery path.

#### Scenario: v5 manifest loads
- **WHEN** the system loads a manifest declaring schema version `5` that satisfies the convention
- **THEN** loading succeeds

#### Scenario: v4 manifest loads
- **WHEN** the system loads a manifest declaring schema version `4`
- **THEN** loading succeeds after an in-place migration
- **AND** a backup of the original file is written beside it
- **AND** the manifest is rewritten at version `5` with the current machine registered
- **AND** the migration is reported on stderr

#### Scenario: Migration leaves ordinary projects unscoped
- **GIVEN** a v4 manifest containing projects with no link target
- **WHEN** the manifest is migrated
- **THEN** every such project has empty machine membership
- **AND** listing, sync, check, and prune behave exactly as they did at v4

#### Scenario: Migration scopes linked projects to the migrating machine
- **GIVEN** a v4 manifest containing a project with a project-level link target
- **WHEN** the manifest is migrated
- **THEN** that project is assigned to the migrating machine with the target recorded on its membership entry

#### Scenario: The backup is written only once
- **GIVEN** a manifest that has already been migrated and whose backup file exists
- **WHEN** the manifest is loaded again
- **THEN** the existing backup is not overwritten

#### Scenario: v3 manifest is rejected
- **WHEN** the system loads a manifest declaring schema version `3`
- **THEN** loading fails with an incompatibility message referencing the current convention and instructing the user to recreate workspaces

### Requirement: Missing project directory is reported, not silently handled

Manifest is the source of truth for project membership and metadata; the filesystem is authoritative for physical presence. Manifest loading SHALL validate path-convention shape only and SHALL NOT fail because a project directory is absent. When a command needs a project's working copy and the directory is absent, the system SHALL report the absence with guidance appropriate to why it is absent: for a project that is unscoped or assigned to the current machine, guidance to restore it; for a project assigned only to other machines, the owning machine alias and guidance to attach it here. In neither case SHALL the system silently create or ignore the directory.

#### Scenario: A missing directory does not break manifest loading
- **WHEN** a manifest entry's directory has been deleted outside `pm`
- **THEN** loading still succeeds and other commands continue to work

#### Scenario: Accessing a missing project reports clearly
- **WHEN** the user switches to or runs a project whose directory is absent and which is unscoped or assigned to this machine
- **THEN** the command fails with a clear message directing the user to restore it (e.g. `pm sync`) and does not silently recreate it

#### Scenario: Accessing a project owned by another machine names that machine
- **WHEN** the user switches to or runs a project assigned only to another machine
- **THEN** the command fails naming the owning machine alias and directing the user to `pm machine attach`
- **AND** it does not suggest `pm sync`, which cannot restore a project this machine does not own
