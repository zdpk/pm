# project-planning-dashboard Specification

## Purpose

Define a manifest-backed, read-only planning portfolio and embedded Projects
dashboard that exposes bounded product, technical, and delivery metadata
without mutating managed repositories or disclosing source content.
## Requirements
### Requirement: Manifest-backed project portfolio inventory

The project planning dashboard SHALL derive its project inventory from
`manifest.json`, which remains the authoritative registry of PM-managed
projects. It SHALL include every project in a non-system workspace exactly once,
regardless of whether the project has a running process, `.project.yaml`,
product descriptor, PRD, or OpenSpec directory.

Each project SHALL have the stable identity `<workspace>/<project-name>`.
Its root SHALL be resolved using the existing strict path and registered-link
semantics. The inventory SHALL NOT discover or adopt untracked directories and
SHALL exclude workspaces whose names begin with `.`.

Each entry SHALL report root availability as `available`, `missing`,
`unreadable`, or `invalid_link`. Missing or unreadable projects SHALL remain in
the response with diagnostics. Entries SHALL be sorted deterministically by
workspace and project name.

#### Scenario: Stopped projects remain visible

- **GIVEN** the manifest contains `personal/blog`
- **AND** no PM process registry contains `personal/blog`
- **WHEN** the portfolio inventory is built
- **THEN** `personal/blog` appears exactly once
- **AND** inclusion does not depend on process state

#### Scenario: Missing project is isolated

- **GIVEN** the manifest contains `work/api`
- **AND** its resolved directory does not exist
- **WHEN** the inventory is built
- **THEN** `work/api` remains visible with availability `missing`
- **AND** other manifest projects are still inspected

#### Scenario: System and untracked directories are excluded

- **GIVEN** a project is registered in `.trash`
- **AND** an untracked repository exists under a normal workspace
- **WHEN** the inventory is built
- **THEN** neither appears in the planning portfolio
- **AND** the dashboard does not mutate the manifest to adopt either one

#### Scenario: Healthy registered link is supported

- **GIVEN** a manifest project has link metadata
- **AND** its convention symlink resolves to the recorded target
- **WHEN** the inventory is built
- **THEN** the target is inspected through existing link semantics
- **AND** the stable identity remains the manifest workspace and project name

### Requirement: Product, PRD, and technical profile projection

A project with a valid `.pm/product.yaml` SHALL expose the descriptor's product
name, kind, summary, status, and stage. It SHALL expose the configured PRD's
relative path, presence state, and source modification time without exposing
the PRD body.

When the descriptor is absent, the project SHALL remain visible using the
manifest project name as its display-name fallback. Product metadata and PRD
state SHALL be reported as not configured rather than inferred from arbitrary
files.

A valid `.project.yaml` SHALL supply language, framework, config version, and a
safe service projection. Before the dashboard relies on service-level language
or presentation priority, PM SHALL add optional typed `language` and `primary`
fields to `ServiceDef` while preserving files that omit them. Each public
service entry SHALL be built from the allowlisted service ID,
project-relative directory, typed language, effective framework, port kind, and
typed primary flag. It MUST NOT expose `dev_cmd`, `path`, environment values,
or command arguments, and it SHALL NOT infer `primary` from an unknown YAML
field. When `.project.yaml` is absent, manifest `proj` metadata MAY be a labeled
`manifest_cache` fallback. Invalid technical config SHALL produce a diagnostic
without suppressing other project data.

Guide availability and recorded repo-spec metadata MAY be displayed, but SHALL
NOT be presented as proof of current repository compliance.

#### Scenario: Configured product and stack are projected

- **GIVEN** a project has valid product and technical descriptors
- **WHEN** it is inspected
- **THEN** product metadata comes from `.pm/product.yaml`
- **AND** technical metadata comes from `.project.yaml`
- **AND** the public result contains no service command

#### Scenario: Descriptor is not adopted

- **GIVEN** a manifest project has no `.pm/product.yaml`
- **WHEN** it is inspected
- **THEN** the manifest project name is used as a fallback display name
- **AND** descriptor state is `missing` and PRD state is `not_configured`
- **AND** no files are created

#### Scenario: Malformed stack does not suppress planning

- **GIVEN** `.project.yaml` is malformed
- **AND** the project's OpenSpec tree is readable
- **WHEN** the project is inspected
- **THEN** technical-profile state is `invalid`
- **AND** OpenSpec planning data is still returned

#### Scenario: Repo-spec record is not compliance proof

- **GIVEN** the manifest records an applied Axum repo spec
- **WHEN** the stack summary is rendered
- **THEN** the recorded ID and version may be shown
- **AND** the project is not labeled compliant without a successful compliance
  check

### Requirement: Read-only OpenSpec filesystem adapter

PM SHALL provide a read-only, repo-local OpenSpec adapter. A valid product
descriptor's `planning.root` SHALL select the OpenSpec root. A valid descriptor
without `planning` SHALL be intentionally not configured and SHALL NOT trigger
inference. Only when the descriptor is absent and `<project>/openspec/` has a
recognizable layout SHALL PM inspect it as `inferred` planning without creating
a descriptor. An invalid descriptor SHALL produce a diagnostic and SHALL NOT
fall through to inference.

The adapter SHALL recognize:

- current capabilities at `<root>/specs/<capability>/spec.md`;
- active changes at direct non-hidden children of `<root>/changes/`, excluding
  `archive`;
- archived changes under `<root>/changes/archive/`;
- `.openspec.yaml`, `proposal.md`, `design.md`, and `tasks.md`;
- delta specs at `<change>/specs/<capability>/spec.md`.

Supported `.openspec.yaml` metadata SHALL include an explicit
`skip_specs: true` declaration. In that case the specs artifact SHALL be
reported as intentionally skipped rather than missing.

The filesystem baseline SHALL resolve schema from the change's
`.openspec.yaml`, then project `openspec/config.yaml`, then `spec-driven`.
Version 1 SHALL derive readiness only for `spec-driven`: `proposal.md`,
`design.md`, and `tasks.md` are required, and at least one delta spec is
required unless `skip_specs: true`. An unsupported custom schema SHALL remain
visible with a diagnostic but SHALL have no readiness or archive-candidate
claim.

Reads of `openspec/config.yaml` SHALL be limited to 128 KiB and reads of each
`.openspec.yaml` to 64 KiB. A malformed or oversized file SHALL be isolated to
its provider or change.

The adapter SHALL expose identifiers, artifact presence, task counts, validation
state, and source modification times. It SHALL NOT expose full proposal,
design, task, or spec bodies in API version 1. Symlinked change directories and
paths escaping the effective project root SHALL be rejected.

Filesystem inspection SHALL work without an `openspec` executable. A compatible
executable MAY add machine-readable validation results in a bounded background
job. Missing executables, incompatible output, non-zero exits, and timeouts
SHALL be sanitized into provider diagnostics and SHALL NOT remove
filesystem-derived planning data.

#### Scenario: Standard OpenSpec tree is projected

- **GIVEN** a project has current specs, two active change directories, and
  archived history
- **WHEN** the adapter inspects it
- **THEN** it returns the current capabilities and two active changes
- **AND** archive entries are reported separately

#### Scenario: Existing legacy OpenSpec is inferred

- **GIVEN** a project has no product descriptor
- **AND** `openspec/` has a recognizable layout
- **WHEN** the project is inspected
- **THEN** provider is reported as `openspec`
- **AND** source is reported as `inferred`
- **AND** no descriptor is created

#### Scenario: Invalid descriptor does not fall through

- **GIVEN** a project has an invalid product descriptor
- **AND** `openspec/` has a recognizable layout
- **WHEN** the project is inspected
- **THEN** the invalid descriptor is diagnosed
- **AND** the OpenSpec tree is not inferred

#### Scenario: OpenSpec CLI is optional

- **GIVEN** a valid OpenSpec filesystem tree
- **AND** no compatible executable is available
- **WHEN** the project is inspected
- **THEN** specs, changes, artifacts, task counts, and freshness are returned
- **AND** validation state is `unavailable`
- **AND** the dashboard remains operational

#### Scenario: Provider-declared specs skip is preserved

- **GIVEN** an active OpenSpec change declares `skip_specs: true`
- **AND** it contains no delta spec
- **WHEN** the adapter inspects it
- **THEN** the specs artifact is reported as `skipped`
- **AND** planning readiness does not report a missing delta spec

#### Scenario: Unsupported schema has no readiness claim

- **GIVEN** an active change resolves to a custom schema unsupported by PM
- **WHEN** the adapter inspects it
- **THEN** the change remains visible with an `unsupported_schema` diagnostic
- **AND** readiness and `archive_candidate` are absent

#### Scenario: One malformed change is isolated

- **GIVEN** one active change contains an unreadable or oversized artifact
- **AND** another active change is valid
- **WHEN** the adapter scans the project
- **THEN** the failing change receives a scoped diagnostic
- **AND** the valid change and other projects retain their data

### Requirement: Separate planning, delivery, quality, and freshness semantics

Each active change SHALL expose four independent dimensions:

- **Planning:** readiness of proposal, design, tasks, and delta specs, with
  explicit provider-declared artifact skips preserved.
- **Delivery:** exact completed and total task counts.
- **Quality:** OpenSpec validation as `valid`, `invalid`, or `unavailable`.
- **Freshness:** latest recognized source modification time, labeled as source
  time rather than Git or implementation activity.

Delivery parsing SHALL count CommonMark task-list items outside fenced code
blocks. `[ ]` is pending; `[x]` and `[X]` are complete; other bracket forms are
ignored. Delivery state SHALL be `no_tasks`, `not_started`, `in_progress`, or
`tasks_complete`. Zero tasks SHALL have no completion percentage and SHALL NOT
mean complete.

`archive_candidate` SHALL be true only when required planning artifacts are
ready, respecting explicit provider-declared skips, at least one task exists and
every task is complete, and validation is `valid`. Completed tasks with
unavailable or invalid validation SHALL remain `tasks_complete` with the
independent quality warning.

PM SHALL NOT combine task lists into one project or portfolio completion
percentage. No task state SHALL be interpreted as merged, deployed, released,
or tested without a future explicit source for that fact.

#### Scenario: Partial checklist is in progress

- **GIVEN** a change has 11 recognized tasks
- **AND** 10 are checked
- **WHEN** delivery is derived
- **THEN** task count is `10/11`
- **AND** delivery is `in_progress`
- **AND** no deployment claim is made

#### Scenario: Completed tasks with unavailable validation are not archive-ready

- **GIVEN** all 17 recognized tasks and required artifacts are complete
- **AND** validation is unavailable
- **WHEN** status is derived
- **THEN** delivery is `tasks_complete`
- **AND** quality is `unavailable`
- **AND** `archive_candidate` is false

#### Scenario: Valid completed change is an archive candidate

- **GIVEN** required artifacts are ready
- **AND** all of a positive number of tasks are complete
- **AND** OpenSpec validation is valid
- **WHEN** status is derived
- **THEN** `archive_candidate` is true
- **AND** the change remains active until its source is actually archived

#### Scenario: Empty checklist is not complete

- **GIVEN** `tasks.md` contains no recognized task item
- **WHEN** delivery is derived
- **THEN** delivery is `no_tasks`
- **AND** completion percentage is absent
- **AND** `archive_candidate` is false

#### Scenario: No portfolio percentage is invented

- **GIVEN** a project has active changes with differently sized task lists
- **WHEN** its summary is rendered
- **THEN** each change retains its exact task ratio
- **AND** no weighted or unweighted project percentage is displayed

### Requirement: Versioned read-only projects API

The shared dashboard listener SHALL expose `GET /api/projects` and
`HEAD /api/projects` on the same allowed hosts and proxy port as the process
dashboard. The endpoint SHALL use a project-specific schema with
`schema_version: 1` and SHALL NOT serialize raw source objects.

The version 1 top-level response SHALL contain only:

- `schema_version`, `generated_at`, and `stale`;
- `summary` counts for projects, configured products, active changes, and
  attention;
- deterministically ordered `projects`;
- global `diagnostics`.

Each project entry SHALL contain only `id`, `workspace`, `project`,
`root_state`, `product`, `prd`, `technical_profile`, `planning`, `freshness`,
and `diagnostics`. Nested objects SHALL also be serialized from explicit
versioned allowlists rather than flattened source objects. Optional values MAY
be null or absent only as defined by the version 1 DTO.

The API SHALL omit absolute paths, link targets, Git remotes, source document
bodies, task text, manifest notes and tags, service commands, environment
values, credentials, logs, command arguments, and raw parser or subprocess
output. Adding a new source-derived field SHALL require an explicit schema and
privacy review rather than automatic serialization.

Successful GET and HEAD responses SHALL include `Cache-Control: no-store`.
`HEAD` SHALL return the same status and representation headers without a body.
Mutation methods SHALL return 405 with `Allow: GET, HEAD`.

#### Scenario: API lists projects rather than only apps

- **GIVEN** the manifest contains seven normal projects
- **AND** only two have running services
- **WHEN** the client requests `GET /api/projects`
- **THEN** the response has `schema_version: 1`
- **AND** it contains seven project entries

#### Scenario: Project error remains a successful partial response

- **GIVEN** one project has an invalid descriptor
- **WHEN** the projects API is requested
- **THEN** the response remains HTTP 200
- **AND** that project contains a sanitized diagnostic
- **AND** healthy projects retain their projections

#### Scenario: Manifest free text is not exposed

- **GIVEN** a manifest project contains a note, tags, and a credential-like
  string
- **WHEN** the projects API is requested
- **THEN** none of those source fields appears in the version 1 response
- **AND** product summary comes only from a valid product descriptor

#### Scenario: Projects API rejects mutation

- **WHEN** a client sends a mutation method to `/api/projects`
- **THEN** the server returns 405 with `Allow: GET, HEAD`
- **AND** no manifest, repository, planning, or process file changes

#### Scenario: Process API remains isolated

- **WHEN** a client requests `/api/dashboard`
- **THEN** PM builds the existing schema version 1 process snapshot
- **AND** it does not scan product descriptors or OpenSpec as a side effect

### Requirement: Incremental caching and narrow failure isolation

Project inspection SHALL use an incremental cache based on recognized source
identity, size, modification time, and relevant directory membership. Unchanged
projects SHALL reuse their derived snapshots. A change to `.pm/product.yaml`,
`.project.yaml`, PRD metadata, OpenSpec configuration, specs, changes, or
recognized artifacts SHALL invalidate only the affected project when possible.

The project cache SHALL have a 30-second TTL and single-flight refresh.
Automatic client refresh SHALL occur no more frequently than once every
30 seconds and only while the Projects view is visible. User-initiated refresh
MAY request immediate revalidation but SHALL coalesce with an in-flight scan.
Blocking filesystem and optional subprocess work SHALL not execute on the
proxy listener's asynchronous request path.

If a global manifest refresh fails and a last-known-good snapshot exists, PM
SHALL return it with `stale: true`, its original generation time, and a
sanitized global diagnostic. Without a prior snapshot, a global failure MAY
return sanitized HTTP 500.

Descriptor input SHALL be bounded as specified by project governance.
Recognized Markdown SHALL be limited to 2 MiB per file and task parsing to
10,000 recognized task items per file. Optional CLI stdout and stderr SHALL each
be bounded to 2 MiB and execution to two seconds. Limit failures SHALL be
isolated to the narrowest source.

#### Scenario: Unchanged sources reuse cache

- **GIVEN** a portfolio snapshot exists
- **AND** recognized fingerprints are unchanged
- **WHEN** `/api/projects` refreshes
- **THEN** cached project projections are reused
- **AND** every Markdown file is not reparsed

#### Scenario: One task edit invalidates one project

- **GIVEN** cached projects `a` and `b`
- **WHEN** a recognized task file in `a` changes
- **THEN** `a` is re-inspected
- **AND** `b` may reuse its cached snapshot

#### Scenario: Concurrent refresh is coalesced

- **GIVEN** portfolio refresh is already running
- **WHEN** several clients request refresh
- **THEN** PM does not launch duplicate full scans or validation processes
- **AND** process-dashboard and routing requests remain responsive

#### Scenario: Last-known-good survives global read failure

- **GIVEN** a valid snapshot was cached
- **AND** the manifest becomes temporarily unreadable
- **WHEN** the API is requested
- **THEN** the cached snapshot is returned with `stale: true`
- **AND** no source file is modified

#### Scenario: Oversized artifact is isolated

- **GIVEN** one recognized Markdown file exceeds 2 MiB
- **WHEN** its project is inspected
- **THEN** the read is bounded
- **AND** the affected artifact receives a size diagnostic
- **AND** other artifacts and projects remain available

### Requirement: Projects overview and detail in the embedded dashboard

The embedded dashboard SHALL provide top-level `Processes` and `Projects`
views. Processes SHALL preserve the current dashboard. Projects SHALL use the
read-only projects API and SHALL require no second runtime server or stable TCP
port.

Version 1 SHALL use hash-based view state for overview and project detail so the
server may retain its exact embedded-SPA route. The overview SHALL show every
inventory project with workspace and product/project name, summary, lifecycle,
technical profile, PRD state, active-change count, freshness, and attention
diagnostics.

The overview SHALL state each project's exact active-change count. It MAY bound
the number of individual changes it enumerates per project, provided the exact
total remains visible, every enumerated change shows its exact task ratio, the
number omitted is stated explicitly, and project detail enumerates every change
without bound. An unbounded enumeration is not required, because a project may
carry enough concurrent changes to make a single overview row taller than the
rows it is meant to be compared against.

The overview SHALL support deterministic filtering by workspace, status, stage,
and attention. A filter control SHALL indicate whether it is currently
constraining the result set. Project detail SHALL separate Product brief, Stack
and standards, Active changes, Current specs, and Archived changes. Archive
history MAY be bounded to recent entries if its total count remains visible.

States SHALL use visible text and not color alone. Loading, empty, stale, and
partial-error states are required. A result set emptied by filtering SHALL name
the constraints that produced it. Diagnostic codes SHALL be presented verbatim
so that identical codes remain recognizable across projects. The view SHALL
contain no control that edits files, checks tasks, creates or archives changes,
mutates project membership, or starts and stops processes.

#### Scenario: User switches between views

- **GIVEN** the embedded dashboard is open
- **WHEN** the user selects Projects
- **THEN** the project portfolio is displayed
- **AND** selecting Processes restores the existing process view
- **AND** no second server starts

#### Scenario: Overview exposes adoption gaps

- **GIVEN** one project has complete governance and planning
- **AND** another has neither
- **WHEN** the overview is rendered
- **THEN** both projects are visible
- **AND** missing descriptor, PRD, and planning states are explicit
- **AND** no progress is inferred for the unconfigured project

#### Scenario: A project with many changes stays comparable

- **GIVEN** a project reports fifteen active changes
- **AND** another reports one
- **WHEN** the overview is rendered
- **THEN** the exact count fifteen is shown
- **AND** the enumerated changes show exact task ratios
- **AND** the number of changes not enumerated is stated
- **AND** opening that project's detail enumerates all fifteen

#### Scenario: Detail separates progress dimensions

- **GIVEN** a change has completed tasks and unavailable validation
- **WHEN** its project detail is rendered
- **THEN** planning, task count, validation, and freshness are separate
- **AND** the UI does not call it ready to archive

#### Scenario: Partial data remains navigable

- **GIVEN** one change has an inspection error
- **WHEN** project detail is rendered
- **THEN** unaffected product, stack, specs, and changes remain visible
- **AND** the failing change has an accessible diagnostic

#### Scenario: An empty filter result explains itself

- **GIVEN** a workspace, a stage, and a search term are applied together
- **WHEN** no project matches
- **THEN** the empty state names the applied constraints
- **AND** it offers a way to clear them

#### Scenario: Project planning has no browser mutations

- **WHEN** the Projects view is rendered
- **THEN** it contains no task toggle, file editor, archive, shell, registration,
  or process-lifecycle control

### Requirement: Project inspection security boundary

All portfolio inspection SHALL remain within the effective root of a
manifest-managed project. A registered linked target MAY be the effective root
only under the project-governance link rules. Descendant symlinks or configured
paths that escape that root SHALL NOT be followed.

Optional OpenSpec validation SHALL invoke only a fixed executable with fixed
argument grammar and no shell. It SHALL use a finite timeout, bounded output,
null stdin, and disabled OpenSpec telemetry. Raw output SHALL not enter the API.

All repository-derived values SHALL be serialized as data and rendered as text,
never injected as HTML. Existing dashboard CSP, exact-host allowlist,
loopback-only binding, `nosniff`, no-referrer, and frame restrictions SHALL
continue to apply. CORS SHALL not be expanded.

#### Scenario: Repository text contains markup

- **GIVEN** a product name or Markdown heading contains HTML or script markup
- **WHEN** Projects renders it
- **THEN** the markup is escaped or displayed as text
- **AND** it does not execute

#### Scenario: OpenSpec identifier contains shell syntax

- **GIVEN** a change identifier contains shell metacharacters
- **WHEN** optional CLI validation is considered
- **THEN** PM rejects it for CLI validation or passes it as one non-shell
  argument
- **AND** no command expansion occurs

#### Scenario: Unknown host cannot read projects

- **GIVEN** a request host is neither a reserved loopback dashboard host nor an
  exact configured dashboard host
- **WHEN** it requests `/api/projects`
- **THEN** it is handled as an unknown application route
- **AND** project metadata is not returned

#### Scenario: Read-only load creates no missing PM state

- **GIVEN** a PM state file or repository metadata file is absent
- **WHEN** the portfolio is read
- **THEN** the scanner returns the appropriate missing state
- **AND** it does not call a loader that creates a default file

### Requirement: Backward-compatible opt-in adoption

The planning dashboard SHALL be additive. Existing installations SHALL not
require a manifest migration, new `config.json` key, OpenSpec executable, or
newly created project files.

The existing `/api/dashboard` schema version 1, registries, proxy host behavior,
dashboard assets, PM commands, and process lifecycle SHALL retain their
semantics. Processes SHALL remain the default view until the user selects
Projects.

Projects lacking `.pm/product.yaml`, `.project.yaml`, PRD, or OpenSpec SHALL
remain valid managed projects and receive explicit missing states. Repeated
dashboard reads SHALL NOT create, normalize, rewrite, archive, or delete any
source or PM state file.

#### Scenario: Existing installation starts without migration

- **GIVEN** a PM installation predates project planning
- **WHEN** the upgraded daemon starts
- **THEN** its existing manifest and config load unchanged
- **AND** the process dashboard remains available
- **AND** no governance files are auto-created

#### Scenario: Process API contract is unchanged

- **WHEN** an existing client requests `/api/dashboard`
- **THEN** it receives the existing schema version 1 process representation
- **AND** no portfolio fields are inserted

#### Scenario: OpenSpec is not a runtime dependency

- **GIVEN** no OpenSpec executable is installed
- **WHEN** the user opens Projects
- **THEN** filesystem-derived planning data remains available
- **AND** validation is explicitly unavailable

#### Scenario: Dashboard reads leave Git state unchanged

- **GIVEN** projects have arbitrary combinations of legacy and new documents
- **WHEN** the project API and UI refresh repeatedly
- **THEN** repository files, mtimes, Git status, manifest state, and OpenSpec
  archive state remain unchanged

