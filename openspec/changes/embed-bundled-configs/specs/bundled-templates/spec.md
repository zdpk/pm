## ADDED Requirements

### Requirement: Released binaries contain the immutable bundled config corpus

When no explicit config repository is configured, every built `pm` and `pmd`
executable SHALL read project configuration manifests and templates from an
immutable corpus embedded at build time. The default source SHALL NOT depend on
the executable's parent directory, the current working directory, network
access, or extraction to a writable directory.

The embedded corpus SHALL include the global manifest, shared manifests,
language/framework manifests, and every file those manifests declare.

#### Scenario: Binary-only release works from an empty directory

- **GIVEN** a release archive contains the PM executable
- **AND** no `configs/` directory or remote config repository is available
- **WHEN** the executable runs a project initialization preview from an empty
  working directory
- **THEN** it resolves the embedded global and framework manifests
- **AND** it can render the declared output without network access

#### Scenario: Relocating the executable preserves the bundle

- **GIVEN** a released executable is renamed or installed in a different
  directory
- **WHEN** a bundled project config command runs
- **THEN** it resolves the same embedded logical paths and bytes
- **AND** no sibling resource lookup is required

#### Scenario: Read-only command does not extract assets

- **GIVEN** bundled mode is active
- **WHEN** `pm project check` or portfolio guide discovery runs
- **THEN** no config asset is written to the active config directory, project,
  current directory, or a temporary extraction directory

### Requirement: Explicit config repositories have strict source precedence

When `config.json.config_repo` is present, its configured checkout SHALL be the
sole project-config source. A missing, malformed, unreadable, or unsafe
configured source SHALL produce a scoped error and SHALL NOT silently fall back
to or merge with the embedded corpus.

When `config_repo` is absent, PM SHALL select the embedded source and
`pm project update` SHALL perform no network operation.

#### Scenario: Valid explicit remote overrides embedded files

- **GIVEN** `config_repo` selects a valid checkout whose template differs from
  the embedded template
- **WHEN** a project config command resolves that template
- **THEN** it uses the configured checkout
- **AND** records provenance from that source

#### Scenario: Invalid explicit remote does not fall back

- **GIVEN** `config_repo` is configured but its checkout has no valid global
  manifest
- **WHEN** a project config command runs
- **THEN** the command fails with a bounded source-scoped diagnostic
- **AND** it does not apply an embedded template

#### Scenario: Bundled update is offline

- **GIVEN** `config_repo` is absent
- **WHEN** `pm project update` runs
- **THEN** it reports that bundled configs are active
- **AND** it performs no clone, pull, or other network request

### Requirement: Embedded config inventory is complete, safe, and bounded

The build SHALL generate a deterministic embedded index ordered by normalized
relative path. It SHALL reject absolute paths, parent traversal, symlinks,
duplicate logical paths, non-regular inputs, a missing global manifest, or a
manifest-declared file that is absent. Hidden declared files SHALL be included.
The aggregate embedded config corpus SHALL NOT exceed 2 MiB.

#### Scenario: Missing declared template fails the build

- **GIVEN** a framework manifest declares `Dockerfile`
- **AND** that source file is absent
- **WHEN** the embedded index is generated
- **THEN** the build fails with the logical manifest and template path
- **AND** no partial bundle is produced

#### Scenario: Hidden managed files are embedded

- **GIVEN** a framework manifest declares `.npmrc` and `.dockerignore`
- **WHEN** the embedded index is generated
- **THEN** both logical paths resolve to their exact checked-in bytes

#### Scenario: Unsafe or oversized corpus fails closed

- **GIVEN** the corpus contains a symlink, unsafe logical path, or exceeds
  2 MiB
- **WHEN** the build inventory runs
- **THEN** the build fails before producing a release binary

### Requirement: Project commands and guide projection share config resolution

Project initialization, synchronization, checking, diffing, and planning guide
projection SHALL use the same selected config source and logical manifests.
The portfolio MAY expose guide IDs, source kind, and recorded repo-spec
metadata, but SHALL NOT expose template bodies or infer compliance.

Projects created from the embedded source SHALL continue to record
`config_version: bundled` until a separate versioning change defines another
public contract.

#### Scenario: Guide availability agrees with project init

- **GIVEN** bundled mode contains the `rust/axum` framework manifest
- **WHEN** project init and portfolio scanning inspect the same project
- **THEN** both resolve `rust/axum` from the embedded source
- **AND** neither consults an unrelated current-directory `configs/` tree

#### Scenario: Bundle upgrade invalidates derived guide data

- **GIVEN** a new binary embeds changed config paths or bytes
- **WHEN** its planning cache fingerprints guide availability
- **THEN** the derived fingerprint differs deterministically
- **AND** no template body is included in the public portfolio response

#### Scenario: Public version label remains backward compatible

- **GIVEN** a project is initialized from the embedded source
- **WHEN** `.project.yaml` is written
- **THEN** `config_version` is `bundled`
- **AND** no unversioned compliance claim is recorded
