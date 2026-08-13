## ADDED Requirements

### Requirement: Machine identity is PM-issued and stored machine-locally

PM SHALL identify a machine by an opaque identifier that PM generates once and
stores in machine-local `config.json` as `machine_id`. The identifier SHALL
NOT be derived from a MAC address, hostname, hardware UUID, or any other
hardware or network attribute, and SHALL remain stable across network
interface changes, hostname changes, and reinstallation from backup. The
identifier SHALL NOT be required as CLI input for any command.

#### Scenario: Identity is generated once and reused
- **GIVEN** a machine whose `config.json` has no `machine_id`
- **WHEN** the user runs `pm machine init laptop`
- **THEN** `config.json` gains a generated `machine_id`
- **AND** subsequent commands reuse that identifier without generating a new one

#### Scenario: Identity survives hostname and interface changes
- **GIVEN** a registered machine
- **WHEN** the system hostname or active network interface changes
- **THEN** `pm` still resolves the machine to the same `machine_id`
- **AND** project membership for that machine is unaffected

#### Scenario: Identity is not written to the portable manifest as a hardware value
- **WHEN** a machine is registered
- **THEN** the manifest contains no MAC address and no platform hardware identifier

### Requirement: The manifest carries a machine registry

`manifest.json` SHALL carry a `machines` registry in which each entry records
the machine's identifier, a unique human-facing alias, and advisory metadata
(`os`, `hostname`, `registered_at`, `last_seen`). The identifier SHALL be the
join key used by project membership. The alias SHALL be the only machine name
accepted or displayed by the CLI. Advisory metadata SHALL NOT affect any
scoping decision.

#### Scenario: Registered machine appears in the manifest
- **GIVEN** an initialized `pm` installation
- **WHEN** the user runs `pm machine init laptop`
- **THEN** the manifest `machines` registry gains an entry with alias `laptop` and the machine's identifier
- **AND** the entry records `registered_at`

#### Scenario: Aliases are unique within the registry
- **GIVEN** a registry that already contains alias `laptop`
- **WHEN** another machine attempts to register or rename to alias `laptop`
- **THEN** the command fails with a duplicate-alias error
- **AND** the registry is unchanged

#### Scenario: Advisory metadata does not drive behavior
- **GIVEN** a registry entry whose recorded `hostname` no longer matches the current host
- **WHEN** the user runs any scoped command
- **THEN** scoping is resolved from `machine_id` alone
- **AND** the mismatch does not change which projects are visible

### Requirement: `pm machine init` registers the current machine

The `pm machine init [alias]` command SHALL register the current machine in
the manifest registry, generating a `machine_id` in `config.json` when none
exists. When no alias is given, the alias SHALL default to a sanitized form of
the system hostname, falling back to a generated name when the hostname is
unusable or already taken. The command SHALL refuse to register when the
current `machine_id` is already present in the registry, unless `--new-id` is
given, which SHALL generate a fresh identifier for this machine.

#### Scenario: Registration with an explicit alias
- **GIVEN** an unregistered machine
- **WHEN** the user runs `pm machine init desktop`
- **THEN** the machine is registered with alias `desktop`
- **AND** `config.json` carries the generated `machine_id`

#### Scenario: Registration defaults the alias to the hostname
- **GIVEN** an unregistered machine whose hostname is `x-mbp`
- **WHEN** the user runs `pm machine init`
- **THEN** the machine is registered with alias `x-mbp`

#### Scenario: Re-registering an already registered machine is refused
- **GIVEN** a machine whose `machine_id` is already in the registry
- **WHEN** the user runs `pm machine init other`
- **THEN** the command fails stating the machine is already registered
- **AND** the registry is unchanged

#### Scenario: A copied identity can be replaced
- **GIVEN** a machine whose `config.json` was copied from another machine, so its `machine_id` is already registered under a different alias
- **WHEN** the user runs `pm machine init desktop --new-id`
- **THEN** a fresh `machine_id` is generated for this machine
- **AND** it is registered with alias `desktop`
- **AND** the pre-existing registry entry is left untouched

### Requirement: `pm machine ls` reports the registry

The `pm machine ls` command SHALL list every registry entry with its alias,
advertised OS, last-seen timestamp, and the number of projects assigned to it,
and SHALL mark which entry is the current machine. The command SHALL be
read-only apart from refreshing `last_seen` for the current machine.

#### Scenario: Listing marks the current machine
- **GIVEN** a registry containing `laptop` (current) and `desktop`
- **WHEN** the user runs `pm machine ls`
- **THEN** both aliases are listed
- **AND** `laptop` is marked as the current machine

#### Scenario: Listing reports assignment counts
- **GIVEN** two projects assigned to `desktop` and none assigned to `laptop`
- **WHEN** the user runs `pm machine ls`
- **THEN** `desktop` reports 2 assigned projects and `laptop` reports 0

### Requirement: Registry entries can be renamed and removed

The `pm machine rename <old> <new>` command SHALL change an entry's alias
without altering its identifier or any project membership. The
`pm machine rm <alias>` command SHALL remove a registry entry, and SHALL
refuse while any project still lists that machine unless `--force` is given,
in which case it SHALL strip that identifier from every project's membership
in the same manifest write. A project whose membership becomes empty through
removal SHALL become unscoped.

#### Scenario: Rename preserves membership
- **GIVEN** project `api` assigned to alias `desktop`
- **WHEN** the user runs `pm machine rename desktop tower`
- **THEN** the entry's alias becomes `tower` and its identifier is unchanged
- **AND** `api` remains assigned to that machine

#### Scenario: Removal is refused while projects reference the machine
- **GIVEN** project `api` assigned to alias `desktop`
- **WHEN** the user runs `pm machine rm desktop`
- **THEN** the command fails naming the referencing projects
- **AND** the registry and every project entry are unchanged

#### Scenario: Forced removal strips membership and can unscope a project
- **GIVEN** project `api` assigned only to alias `desktop`
- **WHEN** the user runs `pm machine rm desktop --force`
- **THEN** the registry entry is removed
- **AND** `api` has empty membership and is therefore visible on every machine

### Requirement: Projects record machine membership in the manifest

A project's manifest entry SHALL carry a `machines` collection in which each
element records a machine identifier and optionally a machine-local link
target for that machine. The collection SHALL be omitted from serialization
when empty.

#### Scenario: Membership is recorded per machine
- **GIVEN** project `api` attached to `laptop` and `desktop`
- **WHEN** the manifest is inspected
- **THEN** the project's `machines` collection contains one element per machine identifier

#### Scenario: An unscoped project serializes without the field
- **GIVEN** a project with no recorded membership
- **WHEN** the manifest is written
- **THEN** the project entry contains no `machines` field

### Requirement: Projects without recorded membership are visible on every machine

A project whose membership collection is empty SHALL be treated as unscoped:
visible, restorable, adoptable, prunable, and switchable on every machine,
exactly as before machine scoping existed. An empty collection SHALL NEVER
mean "assigned to no machine".

#### Scenario: An unscoped project is visible everywhere
- **GIVEN** project `web` with no recorded membership
- **WHEN** the user runs `pm list` on any registered machine
- **THEN** `web` is listed

#### Scenario: An unscoped project participates in reconcile as before
- **GIVEN** project `web` with no recorded membership whose directory is missing and which carries a remote
- **WHEN** the user runs `pm sync`
- **THEN** `web` is restored from its remote

### Requirement: `pm list` is scoped to the current machine by default

`pm list` SHALL show only projects that are unscoped or assigned to the
current machine. It SHALL accept `-A`/`--all-machines` to list every project
regardless of assignment, and `--machine <alias>` to list the projects of a
named machine. The existing `-a`/`--all` flag SHALL retain its meaning of
listing all workspaces and SHALL NOT be repurposed. When a listing includes
projects that are not assigned to the current machine, each such project SHALL
be shown with its owning machine alias.

#### Scenario: Default listing hides projects owned by other machines
- **GIVEN** project `a` assigned to the current machine and project `c` assigned only to `server`
- **WHEN** the user runs `pm list`
- **THEN** `a` is listed and `c` is not

#### Scenario: `--all-machines` lists everything with ownership shown
- **GIVEN** the same manifest
- **WHEN** the user runs `pm list --all-machines`
- **THEN** both `a` and `c` are listed
- **AND** `c` is annotated with the alias `server`

#### Scenario: `--machine` lists another machine's projects
- **WHEN** the user runs `pm list --machine server`
- **THEN** only projects assigned to `server` are listed

#### Scenario: `-a` still means all workspaces
- **GIVEN** projects in workspaces `work` and `labs`, all assigned to the current machine, with current workspace `work`
- **WHEN** the user runs `pm list -a`
- **THEN** projects from both workspaces are listed
- **AND** the flag does not cause projects owned by other machines to appear

### Requirement: `pm machine attach` assigns a project to a machine declaratively

The `pm machine attach <project> [alias]` command SHALL add the named machine
to a project's membership, defaulting to the current machine. When the project
was previously unscoped, attaching SHALL make it scoped to exactly the named
machine. The command SHALL modify only the manifest and SHALL NOT clone, copy,
move, or delete any file, and SHALL NOT contact the named machine. When the
target is not the current machine, the output SHALL state that the assignment
takes effect on that machine's next `pm sync`.

The `pm machine mv <project> <alias>` command SHALL attach the named machine
and detach the current machine in a single manifest write.

#### Scenario: Attaching another machine changes no local file
- **GIVEN** project `a` assigned to the current machine `laptop`
- **WHEN** the user runs `pm machine attach a desktop`
- **THEN** the manifest records `a` as assigned to both `laptop` and `desktop`
- **AND** no file under `base_root` is created, moved, or deleted
- **AND** the output states the change applies on `desktop` at its next sync

#### Scenario: Attaching an unscoped project scopes it
- **GIVEN** project `web` with no recorded membership
- **WHEN** the user runs `pm machine attach web` on machine `laptop`
- **THEN** `web` becomes assigned to `laptop` only
- **AND** it is no longer visible by default on other machines

#### Scenario: Move is a single atomic manifest write
- **GIVEN** project `a` assigned to the current machine `laptop`
- **WHEN** the user runs `pm machine mv a desktop`
- **THEN** the manifest records `a` as assigned to `desktop` and not to `laptop`
- **AND** no intermediate state in which `a` is assigned to both or to neither is persisted

#### Scenario: Attaching a machine that is already assigned is a no-op
- **GIVEN** project `a` already assigned to `desktop`
- **WHEN** the user runs `pm machine attach a desktop`
- **THEN** the command reports that the assignment already exists
- **AND** the manifest is unchanged

### Requirement: Cross-machine attachment requires a portable remote

`pm machine attach` SHALL refuse to attach a project to a machine other than
the current one when the project has no recorded remote, or when the project
is a linked project, because neither can be materialized elsewhere by
`pm sync`. The error SHALL name the reason and, for a missing remote, point at
`pm sync --remotes`. Attaching a project to the **current** machine SHALL NOT
require a remote.

#### Scenario: Attaching a remoteless project elsewhere is refused
- **GIVEN** project `scratch` with no recorded remote
- **WHEN** the user runs `pm machine attach scratch desktop`
- **THEN** the command fails stating the project has no remote to restore from
- **AND** the manifest is unchanged

#### Scenario: Attaching a linked project elsewhere is refused
- **GIVEN** a linked project `widgets`
- **WHEN** the user runs `pm machine attach widgets desktop`
- **THEN** the command fails stating that linked projects are machine-local
- **AND** the manifest is unchanged

#### Scenario: Attaching a remoteless project to this machine is allowed
- **GIVEN** project `scratch` with no recorded remote whose directory exists locally
- **WHEN** the user runs `pm machine attach scratch`
- **THEN** the project is assigned to the current machine

### Requirement: `pm machine detach` separates membership from local files

The `pm machine detach <project> [alias]` command SHALL remove the named
machine from a project's membership, defaulting to the current machine. When
the detached machine is the current one and the project directory exists
locally, the command SHALL require an explicit decision about the local files
— leave them in place (default), move them to `.trash`, or delete them — and
SHALL record any move or delete in the removal history as a detach action.
When the detached machine is not the current one, the command SHALL modify
only the manifest and SHALL NOT touch any file. Detaching SHALL NOT remove the
project from the manifest while any machine still lists it.

#### Scenario: Detaching the current machine asks about local files
- **GIVEN** project `a` assigned to `laptop` and `desktop`, with its directory present on `laptop`
- **WHEN** the user runs `pm machine detach a` on `laptop` in a TTY
- **THEN** the command asks whether to leave, trash, or delete the local directory
- **AND** the manifest records `a` as assigned to `desktop` only
- **AND** the project remains in the manifest

#### Scenario: Detaching leaves files in place by default
- **GIVEN** the same project and a non-interactive run with `--yes`
- **WHEN** the user runs `pm machine detach a --yes`
- **THEN** membership is removed and the local directory is left untouched

#### Scenario: Trashing or deleting on detach is recorded in history
- **GIVEN** project `a` detached from the current machine with the trash option chosen
- **WHEN** the command completes
- **THEN** the directory is moved to `.trash`
- **AND** the removal history records a detach action for `a`
- **AND** the history does not record `a` as unregistered, because it remains in the manifest

#### Scenario: Detaching a remote machine touches no file
- **GIVEN** project `a` assigned to `laptop` and `desktop`, run from `laptop`
- **WHEN** the user runs `pm machine detach a desktop`
- **THEN** only the manifest is modified
- **AND** no file under `base_root` on `laptop` or elsewhere is created, moved, or deleted

#### Scenario: Detaching the last machine unscopes rather than deletes
- **GIVEN** project `a` assigned only to the current machine
- **WHEN** the user runs `pm machine detach a`
- **THEN** the project's membership becomes empty and it is therefore unscoped
- **AND** the project remains in the manifest

### Requirement: Commands that need a working copy report machine-foreign projects

When a command requires a project's working copy and the project is assigned
to other machines but not to the current one, the system SHALL fail with a
message naming the owning machine alias and pointing at `pm machine attach`,
and SHALL NOT clone, create, or silently ignore the project. This applies at
least to `pm switch`, `pm path`, and `pm run`.

#### Scenario: Switching to a foreign project explains ownership
- **GIVEN** project `c` assigned only to `server`
- **WHEN** the user runs `pm sw c` on `laptop`
- **THEN** the command fails stating that `c` is assigned to `server`
- **AND** the message suggests `pm machine attach c`
- **AND** nothing is cloned

#### Scenario: A foreign project is not silently restored
- **GIVEN** the same project with a valid remote
- **WHEN** the user runs `pm sw c`
- **THEN** the project is not cloned into `base_root`

### Requirement: An unregistered machine fails open for reads and closed for mutations

When `config.json` carries no `machine_id`, or carries an identifier absent
from the manifest registry, the system SHALL treat scoping as unresolvable.
Read-only operations — listing, `pm check`, portfolio scans, and the dashboard
— SHALL show every project and emit one warning naming `pm machine init` as
the fix. Membership mutations (`pm machine attach|detach|mv`) and manifest
mutations that depend on scoping (`pm sync --prune`, `pm sync --adopt`) SHALL
refuse to run. Plain `pm sync` restore SHALL remain available.

#### Scenario: An unregistered machine still lists every project
- **GIVEN** a manifest with scoped projects and a machine with no `machine_id`
- **WHEN** the user runs `pm list`
- **THEN** every project is listed
- **AND** a warning names `pm machine init` as the fix

#### Scenario: An unregistered machine cannot prune
- **GIVEN** the same machine
- **WHEN** the user runs `pm sync --prune --yes`
- **THEN** the command fails stating the machine is not registered
- **AND** no manifest entry is removed

#### Scenario: An unknown identifier is treated as unregistered
- **GIVEN** a `machine_id` that is not present in the manifest registry
- **WHEN** the user runs `pm list` and then `pm machine attach a`
- **THEN** the listing succeeds with the warning
- **AND** the attach is refused

#### Scenario: Bootstrap restore still works before registration
- **GIVEN** a fresh machine with a copied manifest and no `machine_id`
- **WHEN** the user runs `pm sync`
- **THEN** missing projects with a remote are restored as before

#### Scenario: A duplicated identity is warned about, not blocked
- **GIVEN** a registry entry whose advisory `hostname` and `os` disagree with the current host
- **WHEN** the user runs a scoped command
- **THEN** a warning suggests `pm machine init --new-id` if `config.json` was copied
- **AND** the command still runs

### Requirement: Machine-local state is never written to the portable manifest

The manifest SHALL NOT carry `base_root`, port assignments, service or process
registries, route projections, daemon state, or log locations. Machine-local
settings SHALL remain in `config.json` and the machine-local state files.
Scoping logic SHALL resolve every filesystem root from machine-local
configuration and never from the manifest.

#### Scenario: A manifest shared between machines carries no path root
- **GIVEN** a machine with `base_root` of `/Users/x/ws`
- **WHEN** the manifest is written and read on a machine with `base_root` of `/home/x/ws`
- **THEN** each machine resolves project paths under its own `base_root`
- **AND** the manifest contains no `base_root` value

#### Scenario: Runtime state stays machine-local
- **WHEN** projects are attached to several machines
- **THEN** port assignments, service records, route projections, and logs remain in machine-local files
- **AND** none of them are added to the manifest

### Requirement: Portfolio and dashboard reads are scoped to the current machine

Portfolio scanning and the dashboard Projects API SHALL enumerate only
projects that are unscoped or assigned to the current machine, and SHALL apply
that scope at enumeration time rather than filtering results afterward. A
project assigned only to other machines SHALL NOT be reported as missing
product, technical, or delivery artifacts, and SHALL NOT contribute to
portfolio diagnostics or cache fingerprints.

#### Scenario: A foreign project produces no governance diagnostics
- **GIVEN** project `c` assigned only to `server` and absent from this disk
- **WHEN** the portfolio is scanned on `laptop`
- **THEN** `c` is not reported as missing a product descriptor or technical profile
- **AND** `c` does not appear in the portfolio entries

#### Scenario: The dashboard shows this machine's projects
- **GIVEN** the same manifest
- **WHEN** the dashboard Projects API is queried on `laptop`
- **THEN** the response contains only projects that are unscoped or assigned to `laptop`

#### Scenario: Scoping does not alter unscoped-project reporting
- **GIVEN** a manifest in which no project has recorded membership
- **WHEN** the portfolio is scanned
- **THEN** every project is scanned exactly as before machine scoping existed
