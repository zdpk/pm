## ADDED Requirements

### Requirement: A linked project is scoped to the machine that holds its target

Because a link's contents exist only at a local target and there is nothing to
clone elsewhere, `pm link` SHALL assign the project to the current machine.
The project SHALL NOT be attachable to another machine, and the failure SHALL
state that linked projects are machine-local. A linked project SHALL therefore
be reported as `elsewhere` — never as a broken link — on machines that do not
own it.

#### Scenario: Linking scopes the project to this machine
- **GIVEN** a git repository at `/ext/widgets` on machine `laptop`
- **WHEN** the user runs `pm link /ext/widgets`
- **THEN** the manifest entry for `widgets` is assigned to `laptop`
- **AND** its link target is recorded under that machine

#### Scenario: A linked project cannot be attached elsewhere
- **GIVEN** a linked project `widgets` owned by `laptop`
- **WHEN** the user runs `pm machine attach widgets desktop`
- **THEN** the command fails stating that linked projects are machine-local
- **AND** the manifest is unchanged

#### Scenario: A linked project is elsewhere, not broken, on other machines
- **GIVEN** a linked project `widgets` assigned only to `laptop`
- **WHEN** the user runs `pm check` on `desktop`
- **THEN** `widgets` is reported as `elsewhere` naming `laptop`
- **AND** it is not reported as a broken link

## MODIFIED Requirements

### Requirement: Manifest records the canonical link target

A linked project's manifest entry SHALL carry the canonical absolute path of
its target inside the membership entry for the machine that holds it, because
a symlink target is a machine-local path. The presence of a link target for
the current machine SHALL be the authoritative signal that the project is a
deliberate symlink rather than a managed (moved/cloned) project. A project
whose membership entry for the current machine has no link target SHALL retain
its existing managed behavior unchanged. A manifest at the previous schema
version that records a single project-level link target SHALL be migrated so
that the target belongs to the migrating machine's membership entry.

#### Scenario: Link target is stored canonically
- **GIVEN** the user links `/ext/../ext/widgets` (a non-canonical path) into `acme`
- **WHEN** the link succeeds
- **THEN** the manifest stores the canonicalized target `/ext/widgets` under the current machine's membership entry

#### Scenario: Managed projects carry no link target
- **GIVEN** a project added via `pm add` (clone or move)
- **WHEN** its manifest entry is inspected
- **THEN** no membership entry carries a link target and the project is treated as managed

#### Scenario: A per-machine target distinguishes ownership
- **GIVEN** a project whose membership records a link target for `laptop` only
- **WHEN** the project is evaluated on `desktop`
- **THEN** `desktop` does not treat the project as one of its own links

#### Scenario: A project-level link target is migrated to the current machine
- **GIVEN** a manifest at the previous schema version containing a project with a project-level link target
- **WHEN** the manifest is migrated
- **THEN** the project is assigned to the migrating machine
- **AND** the recorded target is stored on that machine's membership entry
- **AND** no project-level link target is written
