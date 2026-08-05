# project-governance Specification

## Purpose

Define repository-local product metadata, PRD and planning-provider ownership,
safe incremental adoption, and read-only verification for PM-managed projects.

## Requirements
### Requirement: Versioned repository-local product descriptor

A PM-managed project MAY define product metadata in `.pm/product.yaml`. Version
1 of the descriptor SHALL accept:

```yaml
schema_version: 1
name: Example Product
kind: application
summary: One-line description of the product
status: active
stage: build
prd: docs/product/PRD.md

planning:
  provider: openspec
  root: openspec
```

For schema version 1:

- `schema_version`, `name`, `kind`, `summary`, `status`, `stage`, and `prd`
  SHALL be required.
- `kind` SHALL be one of `application`, `service`, `library`, or `tool`.
- `status` SHALL be one of `active`, `paused`, or `archived`.
- `stage` SHALL be one of `discovery`, `planning`, `build`, `operate`, or
  `sunset`.
- `planning` MAY be omitted during incremental adoption.
- when `planning` is present, `provider` SHALL be `openspec` and `root` SHALL
  default to `openspec`.
- unknown fields and unsupported schema versions SHALL be rejected rather than
  silently ignored.

The descriptor SHALL be limited to 64 KiB. Product names SHALL be limited to 120
Unicode scalar values and summaries to 500. Invalid descriptors SHALL not make
the project disappear; they SHALL produce a project-scoped diagnostic.

#### Scenario: Valid descriptor supplies product metadata

- **GIVEN** `.pm/product.yaml` contains a valid version 1 descriptor
- **WHEN** PM inspects the project
- **THEN** the descriptor supplies product name, kind, summary, status, stage,
  and PRD pointer
- **AND** its metadata source is identified as `.pm/product.yaml`

#### Scenario: Product planning is not yet adopted

- **GIVEN** a valid product descriptor omits `planning`
- **WHEN** PM inspects the project
- **THEN** the product metadata remains valid
- **AND** planning is reported as not configured
- **AND** PM does not infer or inspect an existing `openspec/` directory
- **AND** PM does not create an OpenSpec tree

#### Scenario: Unsupported version is explicit

- **GIVEN** `.pm/product.yaml` declares an unsupported `schema_version`
- **WHEN** PM inspects the project
- **THEN** descriptor state is `unsupported_version`
- **AND** a sanitized diagnostic identifies the version
- **AND** other project sources continue to be inspected

#### Scenario: Unknown field is not silently discarded

- **GIVEN** `.pm/product.yaml` contains an unknown or misspelled field
- **WHEN** PM validates the descriptor
- **THEN** descriptor state is `invalid`
- **AND** the diagnostic identifies the invalid field
- **AND** no normalized descriptor is written back to disk

#### Scenario: Descriptor size is bounded

- **GIVEN** `.pm/product.yaml` exceeds 64 KiB
- **WHEN** PM inspects the project
- **THEN** PM stops the descriptor read at the documented limit
- **AND** descriptor state is `too_large`
- **AND** inspection of the project and portfolio remains bounded

### Requirement: Product and technical configuration remain separate

`.pm/product.yaml` SHALL own product identity, lifecycle, and document pointers.
`.project.yaml` SHALL continue to own language, framework, config version,
includes, and local service execution.

PM SHALL NOT add or persist product fields through the existing typed
`.project.yaml` load/save workflow. Product descriptor reads, product dashboard
reads, and planning checks SHALL NOT rewrite `.project.yaml`.

The manifest's cached `proj` metadata MAY be used as a labeled fallback when
`.project.yaml` is absent, but SHALL NOT become the product metadata authority.
Existing repo-spec metadata SHALL remain an applied-template record and SHALL
NOT be represented as an OpenSpec version or proof of current compliance.

#### Scenario: Product metadata does not enter runtime config

- **GIVEN** a project has valid `.project.yaml` and `.pm/product.yaml` files
- **WHEN** PM reads or displays project governance state
- **THEN** technical fields come from `.project.yaml`
- **AND** product fields come from `.pm/product.yaml`
- **AND** neither source is rewritten

#### Scenario: Technical sync preserves the product descriptor

- **GIVEN** a project has a product descriptor
- **WHEN** the existing `pm project sync` workflow updates technical config
- **THEN** `.pm/product.yaml` is not parsed, rewritten, or deleted by that
  workflow

#### Scenario: Manifest stack cache is labeled

- **GIVEN** `.project.yaml` is absent
- **AND** the manifest contains cached `proj` language and framework data
- **WHEN** project metadata is projected
- **THEN** it is labeled `manifest_cache`
- **AND** PM does not claim that the checkout currently conforms to the
  corresponding stack guide

### Requirement: PRD and planning paths are contained by the effective project root

The `prd` and `planning.root` fields SHALL be non-empty, project-relative paths.
Absolute paths, parent-directory components, and paths whose canonical
resolution escapes the effective project root SHALL be rejected.

For a normal managed project, the effective root SHALL be its healthy convention
directory. For a linked project, the effective root SHALL be the recorded
canonical link target only when the convention symlink resolves to that same
existing directory. Missing projects, broken links, drifted links, links
replaced by directories, and unexpected symlinks SHALL be diagnosed but SHALL
NOT be scanned.

A descendant symlink SHALL NOT authorize access outside the effective root. PM
SHALL expose only the PRD's repository-relative path, existence state, and
source modification time; the version 1 portfolio API SHALL NOT return its body.

#### Scenario: Safe PRD path is accepted

- **GIVEN** `prd: docs/product/PRD.md`
- **AND** the file is a regular file inside the effective project root
- **WHEN** PM inspects the descriptor
- **THEN** PRD state is `present`
- **AND** the public projection contains only the relative path and metadata

#### Scenario: Parent path is rejected

- **GIVEN** `prd: ../private.md`
- **WHEN** PM validates the descriptor
- **THEN** PRD state is `invalid_path`
- **AND** PM does not read the target

#### Scenario: Descendant symlink escape is rejected

- **GIVEN** the configured PRD or planning path traverses a symlink to a file
  outside the effective project root
- **WHEN** PM resolves the path
- **THEN** the source is rejected without reading the external target
- **AND** a PRD escape has PRD state `invalid_path` and diagnostic
  `prd.path_escape`
- **AND** a planning-root escape has planning state `invalid` and diagnostic
  `openspec.path_escape`
- **AND** the external file is not read or exposed

#### Scenario: Healthy linked project uses its recorded target

- **GIVEN** a linked project's convention symlink resolves to its existing
  recorded target
- **WHEN** PM resolves governance paths
- **THEN** that recorded target is the effective root
- **AND** the manifest identity remains `<workspace>/<project>`

#### Scenario: Drifted linked project is not scanned

- **GIVEN** a linked project's convention symlink resolves somewhere other than
  its recorded target
- **WHEN** PM inspects project governance
- **THEN** the project receives a link-drift diagnostic
- **AND** neither the drifted nor recorded repository content is scanned

### Requirement: PRD and OpenSpec have distinct lifecycle roles

The PRD SHALL record durable product problem, users, goals, non-goals, product
principles, and success criteria. Current behavioral requirements SHALL live
under the configured planning provider's current specifications. A planned
implementation change SHALL live under the provider's active changes and SHALL
carry the artifacts required by the resolved provider schema.

Completing a change SHALL NOT require copying its task state into the PRD or
manifest. Archiving a change SHALL preserve its historical artifacts and update
the provider's current specifications according to that provider's workflow.

Dashboard projections and planning checks SHALL treat archived changes as
history, never as active delivery work.

#### Scenario: Durable direction stays outside a change proposal

- **GIVEN** a feature changes how PM behaves but not its durable product mission
- **WHEN** the work is planned
- **THEN** the change is recorded in OpenSpec
- **AND** the PRD is not given a duplicate implementation checklist

#### Scenario: Product direction change updates both appropriate layers

- **GIVEN** PM adopts a new durable product goal that requires implementation
- **WHEN** the goal is approved
- **THEN** the PRD records the durable direction
- **AND** a separate OpenSpec change records the implementation delta and tasks

#### Scenario: Archive is not active progress

- **GIVEN** a completed change exists under `changes/archive/`
- **WHEN** PM calculates active planning state
- **THEN** that change contributes only to archive history
- **AND** its historical task checkboxes do not contribute to active task counts

### Requirement: Planning bootstrap is explicit and non-destructive

PM SHALL provide an explicit planning bootstrap workflow:

```text
pm planning init [@workspace/project] [--name <name>] [--kind <kind>]
                 [--summary <text>] [--status <status>] [--stage <stage>]
                 [--prd <path>] [--planning-root <path>] [--dry-run]
```

The workflow SHALL default to the registered project containing the current
directory. It SHALL refuse to overwrite an existing `.pm/product.yaml`. It MAY
detect existing likely PRD and OpenSpec paths, but SHALL preserve existing files
and record pointers rather than move or rewrite them.

Product options SHALL support `--name`, `--kind`, `--summary`, `--status`, and
`--stage`. Interactive mode SHALL prompt for missing required values. In
non-interactive mode, `name` SHALL default to the manifest project name,
`status` to `active`, and `stage` to `planning`; `--kind` and `--summary` SHALL
be required. `--planning-root` MAY adopt only an existing recognizable safe
OpenSpec root and SHALL NOT initialize or rewrite it.

When multiple PRD candidates exist, a non-interactive invocation SHALL require
an explicit `--prd`. `--dry-run` SHALL show every file that would be created and
SHALL make no changes. PM SHALL NOT invoke `openspec init` implicitly.

#### Scenario: Bootstrap creates a new descriptor by preview

- **GIVEN** a registered project has no descriptor
- **AND** the user supplies the required product fields and PRD path
- **WHEN** `pm planning init --dry-run` is invoked
- **THEN** the planned descriptor and optional new PRD are shown
- **AND** no file is created

#### Scenario: Non-interactive bootstrap requires semantic fields

- **GIVEN** a registered project has no descriptor
- **AND** planning bootstrap runs without a TTY
- **WHEN** either `--kind` or `--summary` is absent
- **THEN** PM fails before writing
- **AND** it identifies the missing product option

#### Scenario: Existing descriptor is preserved

- **GIVEN** `.pm/product.yaml` already exists
- **WHEN** `pm planning init` is invoked
- **THEN** PM refuses to overwrite it
- **AND** the existing file is unchanged

#### Scenario: Existing PRD is adopted by pointer

- **GIVEN** a project has one existing safe PRD candidate
- **WHEN** the user confirms planning bootstrap
- **THEN** the descriptor points to that file
- **AND** the PRD is not moved or rewritten

#### Scenario: Ambiguous PRDs require an explicit choice

- **GIVEN** multiple likely PRD files exist
- **WHEN** planning bootstrap runs without a TTY and without `--prd`
- **THEN** it fails before writing
- **AND** it identifies the need for an explicit relative PRD path

### Requirement: Planning status and check are read-only

PM SHALL provide provider-neutral status and diagnostic workflows:

```text
pm planning status [@workspace/project] [--all] [--json]
pm planning check [@workspace/project] [--all] [--strict] [--json]
```

Both workflows SHALL use the same normalized project-planning model as the
portfolio API and SHALL be read-only. `status` SHALL summarize configured and
missing governance state. `check` SHALL validate descriptor structure, path
containment, technical-profile readability, planning-provider structure, and
available provider validation.

Without `--strict`, missing optional adoption and unavailable provider tooling
SHALL be warnings. With `--strict`, invalid descriptors, unsafe paths, malformed
planning data, or failed provider validation SHALL produce a non-zero result.
PM SHALL NOT silently elevate missing optional adoption to an error before an
explicit policy change.

#### Scenario: Default check diagnoses without writing

- **GIVEN** a project has an invalid product descriptor
- **WHEN** `pm planning check` is invoked
- **THEN** it reports a stable diagnostic
- **AND** no repository or PM state file changes

#### Scenario: Strict check fails invalid planning data

- **GIVEN** an active change fails available OpenSpec validation
- **WHEN** `pm planning check --strict` is invoked
- **THEN** the command exits non-zero
- **AND** its human and JSON modes identify the failing project and change

#### Scenario: Missing OpenSpec executable is non-fatal by default

- **GIVEN** a valid filesystem planning tree and no `openspec` executable
- **WHEN** `pm planning check` is invoked without `--strict`
- **THEN** filesystem checks still run
- **AND** provider validation is reported as unavailable
- **AND** the command does not install or download a tool
