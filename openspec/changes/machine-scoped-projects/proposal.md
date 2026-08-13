## Why

PM's manifest is portable by design: `manifest.json` declares what PM manages,
`config.json` holds machine-local settings, and `pm sync` reconstructs the
layout on any machine. That model assumes every machine is meant to hold every
project. It breaks the moment a person deliberately splits work across
machines — project `a` on the laptop and the desktop, `b` on the desktop and
the server, `c` on the server only.

The manifest cannot express that today, and every reconcile path reads the
absence of a directory as drift:

- `pm list` shows every registered project regardless of where it is meant to
  live, so the list stops describing the machine the user is sitting at.
- `pm sync` treats every entry carrying a remote as a restore candidate, so a
  single sync on any machine clones the entire portfolio onto it.
- `pm check` reports every project belonging to another machine as
  `missing-restorable`. Those false positives are permanent and grow with the
  number of machines, which buries real drift.
- `pm sync --prune` offers to delete those same entries, because "directory
  missing on disk" is indistinguishable from "this project lives on a
  different machine". This is a manifest data-loss path whose likelihood
  increases with each machine added.
- The planning portfolio scan (`PortfolioScanner::scan_manifest`) walks every
  manifest project and reports absent product and technical artifacts for
  projects whose files are simply not present locally.

A second, quieter problem already exists in the v4 schema: `Project.link`
records a symlink target, which is an inherently machine-local absolute path,
inside the portable manifest. `project-link` documents links as machine-local
and `path-reconcile` handles "target missing on this machine" as a broken
link, but the manifest still carries one global value for a per-machine fact.

## Decision

Add machine identity and per-project machine membership as first-class
manifest concepts, and scope every filesystem-facing operation to the current
machine.

Machine identity is a PM-issued opaque identifier stored in machine-local
`config.json`, paired with a human-facing alias in a manifest-level registry.
Identity is self-declared and is never derived from hardware or network
attributes. Membership is declarative: attaching a project to another machine
edits only the manifest, and takes effect when that machine next runs
`pm sync`.

Backward compatibility is absolute: a project with no recorded membership is
visible and manageable on every machine, so the v4 to v5 migration changes no
observable behavior until the user opts a project into scoping.

## What Changes

- **Machine identity.** `config.json` gains a PM-issued `machine_id`.
  `manifest.json` gains a `machines` registry mapping each id to an alias plus
  advisory metadata (`os`, `hostname`, `registered_at`, `last_seen`). All CLI
  input and output uses the alias; ids are internal.
- **Membership.** `Project` gains `machines: Vec<ProjectMachine>` where
  `ProjectMachine { id, link }`. An empty vector means unscoped — visible
  everywhere — which preserves v4 behavior for every existing project.
- **`link` becomes per-machine.** The top-level `Project.link` is migrated
  into the current machine's `ProjectMachine.link`, resolving the existing
  mismatch between a portable field and a machine-local value.
- **New `pm machine` command group**: `ls`, `init`, `rename`, `rm`, `attach`,
  `detach`, `mv`.
- **Scoped reads.** `pm list` defaults to the current machine and gains
  `-A/--all-machines` and `--machine <alias>`. The existing `-a/--all` keeps
  its current meaning (all workspaces) and is not repurposed.
- **Scoped reconcile.** Restore, adopt, prune, and orphan classification
  consider only projects assigned to the current machine. Projects assigned
  elsewhere get a distinct `elsewhere` status in `pm check` and are never
  orphan, prune, or restore candidates.
- **Scoped portfolio.** Planning scans and the dashboard Projects API report
  the current machine's projects.
- **Manifest schema version 5**, with automatic in-place migration from v4.

## Capabilities

### New Capabilities

- `machine-scoping`: machine identity, the manifest machine registry,
  per-project membership, membership mutation commands, scoped listing, and
  the fail-open/fail-closed rule for an unregistered machine.

### Modified Capabilities

- `path-reconcile`: restore, adopt, prune, and `pm check` classification are
  scoped to the current machine; `elsewhere` is added to the drift taxonomy.
- `project-link`: the canonical link target is recorded per machine rather
  than once per project.
- `path-convention`: manifest schema version becomes 5 and, unlike the v3 to
  v4 step, an automatic migration is provided.

## Source-of-Truth Boundaries

| Fact | Authority | Portable |
|------|-----------|----------|
| Which machines exist, and their aliases | `manifest.json` `machines` | yes |
| Which machines a project belongs to | `manifest.json` `project.machines` | yes |
| Which machine *this* is | `config.json` `machine_id` | **no** |
| Where `base_root` is on this machine | `config.json` `base_root` | **no** |
| A project's symlink target on a machine | `manifest.json` `project.machines[].link` | yes, but keyed per machine |
| Whether a directory exists here | filesystem | n/a |
| Ports, services, routes, daemon, logs | machine-local state files | **no** |

`config.json` is already documented as machine-local. This change makes that
boundary load-bearing: copying `config.json` between machines now duplicates
machine identity, which the design addresses with advisory detection.

## Impact

- **Models and config**: `src/models.rs` (`Config.machine_id`,
  `Manifest.machines`, `Machine`, `Project.machines`, `ProjectMachine`,
  `HistoryAction::Detached`), `src/config.rs` (`MANIFEST_VERSION` 4 to 5, v4
  to v5 migration alongside the existing ports migration precedent).
- **Reconcile**: `src/reconcile.rs` (`classify` machine filter, new
  `elsewhere` classification, prune and adopt eligibility).
- **Commands**: new `src/commands/machine.rs`; changes to `sync.rs`,
  `check.rs`, `list.rs`, `switch.rs`, `path.rs`, `add.rs`, `link.rs`,
  `remove.rs`, `workspace.rs`.
- **CLI**: `src/cli.rs` gains the `Machine` subcommand group and the list
  filters; shell completion regenerates.
- **Planning and dashboard**: `src/planning/scanner.rs` and
  `src/commands/proxy/dashboard_projects.rs` scope to the current machine.
- **Docs**: `README.md` (multi-machine workflow, portable versus machine-local
  file table), `docs/product/PRD.md` if multi-machine becomes stated product
  direction.

## Non-Goals

- Synchronizing `manifest.json` between machines. PM continues to leave
  transport to the user (dotfiles repository, cloud drive, `scp`). This change
  makes the manifest safe to share; it does not ship a sync mechanism.
- Remote execution. `pm` never reaches another machine's filesystem, daemon,
  or shell. Cross-machine effects are always applied locally by that machine's
  own `pm sync`.
- Conflict resolution for concurrent manifest edits on two machines. Last
  writer wins, as today; the transport layer owns merge.
- Per-machine `base_root` overrides in the manifest. `base_root` stays in
  `config.json`.
- Machine-scoped ports, services, or routes. Those state files are already
  machine-local and stay that way.
- Automatic assignment of existing projects to the current machine on upgrade.
  Scoping is opt-in.
