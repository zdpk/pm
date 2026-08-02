## MODIFIED Requirements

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
