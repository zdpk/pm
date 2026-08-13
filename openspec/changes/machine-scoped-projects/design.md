## Context

`strict-path-convention` (v4) established the desired/observed model: the
manifest declares what PM manages, the filesystem is authoritative for whether
a directory physically exists, and `path-reconcile` closes the gap in both
directions. Every rule in that model is written for a single machine. A
manifest entry with no directory on disk has exactly one meaning today —
drift — and reconcile acts on it: restore it from `remote`, or offer to prune
it.

Multi-machine ownership adds a second meaning for the same observation: the
project is not supposed to be here. The two are indistinguishable from the
filesystem alone, so the distinction has to be declared in the manifest, and
every consumer of "missing" has to learn the difference.

The blast radius is therefore not the schema. It is `src/reconcile.rs`
(`classify`), `src/commands/sync.rs` (restore/adopt/prune plans),
`src/commands/check.rs`, `src/commands/list.rs`, and
`src/planning/scanner.rs` — every place that currently equates the manifest
with "what should be on this disk".

## Decisions

### D1. Machine identity is PM-issued, not derived

Identity is a random opaque id generated once by PM and stored in
machine-local `config.json` as `machine_id`. It is never derived from a MAC
address, hostname, hardware UUID, or `/etc/machine-id`.

Derived identifiers were considered and rejected for concrete reasons:

- **MAC address**: not stable. It differs per interface (Wi-Fi, Ethernet,
  dock, VPN, `docker0`), and macOS randomizes private Wi-Fi addresses per
  network, so "the first NIC" can differ between two runs on the same machine.
  It is also a hardware identifier that would be committed to whatever
  repository carries `manifest.json`.
- **Hostname**: user-mutable and collision-prone (`MacBook-Pro.local`).
- **Hardware or platform UUID**: platform-specific to read, and cloned
  wholesale by VM images and disk restores.

A self-declared id survives NIC changes, hostname changes, and OS
reinstalls-from-backup, and it puts no hardware identifier in a shared file.
Its one weakness — an id can be copied — is handled by D9.

### D2. Two-level naming: opaque id, human alias

The id is the join key and is immutable. The alias lives in the manifest
registry, is unique across the registry, and is what the user types and reads.
Renaming a machine is a registry edit that no project entry has to follow.

```jsonc
// manifest.json
"machines": [
  {
    "id": "01JQ8F3K2M7XZ4V0",
    "alias": "mbp",
    "os": "macos",              // advisory
    "hostname": "x-mbp",        // advisory
    "registered_at": "2026-08-05T...",
    "last_seen": "2026-08-05T..."
  }
]
```

`os` and `hostname` are advisory only. Nothing branches on them; they exist so
`pm machine ls` is readable and so D9 can warn.

### D3. Membership is a per-project set of structured entries

```jsonc
// manifest.json → projects[]
"machines": [
  { "id": "01JQ8F3K2M7XZ4V0" },
  { "id": "01JR0T5N9P2WA6C1", "link": "/ext/widgets" }
]
```

A structured entry rather than a bare id list, because there is already a
machine-local fact stored per project: the symlink target (D4). Future
per-machine facts (a `dir` override, a per-machine `base_root` escape hatch)
extend the same entry instead of adding parallel maps.

Serialization uses `#[serde(default, skip_serializing_if = "Vec::is_empty")]`,
so single-machine manifests are byte-identical to today's apart from the
version bump and the registry.

### D4. `link` moves from the project to the machine entry

`Project.link` records a canonical absolute path on one specific machine, yet
it lives in the portable manifest. `project-link` already documents links as
machine-local and `path-reconcile` already treats a missing target as the
"unavailable on this machine" case, so the field's placement contradicts its
documented semantics.

The v5 migration moves the existing top-level `link` into the current
machine's `ProjectMachine.link` — which necessarily implies that a project
with a link and no membership becomes scoped to the migrating machine, because
an unscoped project cannot carry a per-machine link. This is the only case
where migration adds membership, and it is a correction rather than a
behavior change: a linked project was already unusable anywhere else.

The top-level field is read on load for v4 manifests and is not written by v5.

### D5. `elsewhere` is a distinct classification, not a variant of orphan

`ReconcileReport` gains `elsewhere: Vec<&Project>`. A project whose membership
is non-empty and excludes the current machine is placed there before any other
rule runs, and is excluded from `orphans`, `untracked` matching, restore
plans, and prune eligibility.

This ordering matters: prune's eligibility test today is "no directory on
disk". Filtering `elsewhere` first means the prune path can never see a
foreign project, rather than relying on a later guard that a future refactor
could drop.

| State | Manifest | Membership | Disk | Action class |
|-------|----------|-----------|------|--------------|
| orphan | has entry | here or unscoped | missing | restore or prune |
| **elsewhere** | has entry | excludes here | missing | **report only** |
| untracked | no entry | n/a | git dir | adopt |
| conflict | has entry | here or unscoped | mismatched | diagnostic |

### D6. Attach is declarative; nothing reaches another machine

`pm machine attach a desktop` writes one manifest entry. It does not clone,
copy, or contact anything. The project materializes on `desktop` when
`desktop` next loads the shared manifest and runs `pm sync`.

The corollary is that the CLI must say so. Attach output states that the
change takes effect on the target machine's next sync, so the user is not left
believing files moved.

`pm machine mv <project> <alias>` is attach-then-detach in one manifest write,
never a partial application.

### D7. Attaching to another machine requires a portable remote

A project with `remote: None` cannot be restored anywhere else — `pm sync` has
nothing to clone. Attaching such a project to another machine would create an
entry that is permanently `elsewhere` on the source machine and permanently
unrestorable on the target.

`pm machine attach` therefore refuses when the target is not the current
machine and the project has no remote, pointing at `pm sync --remotes` to
populate it. Attaching to the *current* machine has no such requirement: the
files may already be here.

Linked projects are refused for the same reason and more strongly — a link's
bytes exist only at a local target.

### D8. Detach separates manifest membership from local files

Detaching the **current** machine is the only case that can touch files, and
it always asks. The three outcomes reuse the existing removal vocabulary:
leave the directory in place (default), move it to `.trash`, or delete it.
The manifest entry survives because other machines still own the project, so
`HistoryAction::Unregistered` would be a false record. A new
`HistoryAction::Detached` records the local file action instead, keeping the
invariant that no PM-initiated data loss is unrecorded.

Detaching a **remote** machine writes only the manifest. That machine will
later observe a directory it no longer owns. It is reported as untracked-like
drift and is **never** deleted automatically; the user prunes it there
deliberately.

### D9. An unregistered machine fails open for reads, closed for writes

`config.json` may hold no `machine_id` (fresh install, or a manifest carried
to a machine that has not registered), or an id absent from the registry (the
registry entry was removed, or the manifest predates this machine).

Symmetric failure is wrong in both directions. Hiding scoped projects would
make PM look broken and destroy the user's list. Allowing prune under an
unknown identity would delete entries the machine cannot reason about.

So the rule is split:

- **Reads fail open.** Listing, `pm check`, planning, and the dashboard show
  every project, with a warning naming the fix (`pm machine init <alias>`).
- **Mutations fail closed.** `pm sync --prune`, `pm sync --adopt`, and all
  `pm machine attach|detach|mv` refuse until the machine is registered.

Plain `pm sync` (restore only) stays available: restoring a project that is
not supposed to be here wastes disk, but it destroys nothing, and blocking the
first sync on a fresh machine would break the primary bootstrap path.

**Duplicate identity** cannot be detected with certainty from one side. The
registry's advisory `hostname` and `os` give a heuristic: when the current
host disagrees with the recorded values, PM warns once and suggests
`pm machine init --new-id` if `config.json` was copied. The warning never
blocks — a user who legitimately renamed their host must not be locked out.

### D10. Alias resolution is manifest-scoped and unambiguous

Aliases are unique within the registry, validated on `init` and `rename`
against the same shape rule as project names. `pm machine rm` refuses while
any project still lists that machine, unless `--force` is given, which strips
the id from every project entry in the same write. A project whose membership
becomes empty through removal returns to unscoped (visible everywhere) — the
same meaning D3 assigns to an empty set, so no third state exists.

### D11. `base_root` stays out of the manifest

Machines legitimately differ (`/Users/x/ws` versus `/home/x/ws`). `base_root`
already lives in machine-local `config.json`, and this change does not move
it. What it adds is the explicit requirement that no scoping code path reads a
path root from the manifest, so a shared manifest never carries one machine's
filesystem layout to another.

The same reasoning covers `ports.json`, `services.json`, `routes.json`,
`foreground-processes.json`, `daemon.pid`, and `logs/`: all observed local
runtime state, none of it portable. The change documents this inventory
because sharing a manifest invites users to share the whole config directory,
which would collide port assignments and PIDs across machines.

### D12. Reads that assume a working copy are scoped, not filtered late

`PortfolioScanner::scan_manifest` and the dashboard Projects API enumerate
manifest projects and then inspect local artifacts. Left unscoped, every
foreign project would report a missing `.pm/product.yaml`, a missing
`.project.yaml`, and no OpenSpec state — noise indistinguishable from a real
governance gap.

Both scope to the current machine at enumeration time rather than filtering
results afterward, so foreign projects never enter the cache fingerprint or
the diagnostic set.

## Migration

Manifest v4 to v5 is automatic and in-place, following the precedent set by
the `ports.json` v1 to v2 migration in `src/config.rs` (write a `.bak` beside
the file, migrate, log to stderr).

1. Read a v4 manifest. Write `manifest.json.bak.v4` if absent.
2. If `config.json` has no `machine_id`, generate one.
3. Register the current machine in `machines` with an alias derived from the
   sanitized hostname, falling back to `machine-1` on collision or an
   unusable hostname.
4. For every project: leave `machines` empty (unscoped) **except** projects
   with a top-level `link`, which become `[{ id: <current>, link: <target> }]`
   per D4.
5. Bump `version` to 5 and save.

Observable behavior after migration is unchanged for every non-linked project:
an empty membership set means visible everywhere, so lists, sync, check, and
prune behave exactly as they did. Scoping begins only when the user runs
`pm machine attach` or `detach`.

Downgrade is not supported: a v5 manifest loaded by a v4 binary fails the
existing version check with the established incompatibility error. The `.bak`
file is the documented recovery path.

## Failure Isolation and Security

- **Prune is the data-loss path and gets structural protection.** Foreign
  projects are removed from the candidate set during classification (D5), not
  by a guard at the call site, and prune additionally refuses to run on an
  unregistered machine (D9).
- **No automatic deletion of files a machine no longer owns.** A directory
  whose membership was revoked elsewhere is reported, never removed.
- **No hardware identifiers in shared files.** D1 keeps MAC addresses and
  platform UUIDs out of the manifest entirely.
- **Alias and id are not secrets but are user-visible metadata.** The advisory
  `hostname` field is the only host-derived value written to the manifest; it
  is optional and can be cleared with `pm machine rename` semantics without
  breaking joins, since the id is the key.
- **Link targets remain unexposed across machines.** Moving `link` into a
  per-machine entry means another machine's absolute paths are still present
  in the shared manifest, exactly as today. This change does not widen that
  exposure, but it does make it structured; the dashboard's existing rule
  against exposing link targets continues to apply.
- **Partial failure**: every membership mutation is a single manifest write.
  A failed write leaves the previous membership intact, and `pm machine mv`
  can never leave a project attached to both or neither.

## Rejected Alternatives

- **MAC address or hostname as identity.** Rejected in D1: unstable across
  interfaces and networks, mutable, and a hardware identifier in a shared
  file.
- **Bare `machines: ["id"]` string list.** Rejected in D3: leaves the
  machine-local `link` value with nowhere correct to live and forces a
  parallel map for any future per-machine field.
- **Empty membership means "no machine".** Rejected: it would make the v4 to
  v5 migration hide every project until the user attached them one by one.
  Empty means unscoped.
- **A separate `machine.json` identity file.** Rejected: `config.json` is
  already the documented machine-local file. A third file adds a path to
  forget when documenting what must not be shared.
- **Workspace-level membership.** Attractive when machines map to work
  contexts, but the stated need is per-project overlapping sets (`a` on 1 and
  2, `b` on 2 and 3). Workspace membership would require a project-level
  override anyway, so project-level alone is the smaller correct model.
  Workspace-level defaults can be added later without a schema break.
- **A `--machine` flag on `pm sync`.** `pm sync` acts on the local filesystem;
  it cannot sync a machine it is not running on. Offering the flag would imply
  remote execution that D6 explicitly excludes.
- **Repurposing `pm list -a` for machines.** `-a/--all` already means all
  workspaces. Reusing it would silently change the meaning of an existing flag
  in scripts and shell history.

## Verification

- Classifier unit tests over hand-built manifests covering: unscoped project
  visible everywhere, project scoped elsewhere never classified as orphan,
  project scoped elsewhere never in a prune or restore plan, project scoped
  here behaving exactly as v4.
- Migration test: a v4 manifest with a linked project and several plain
  projects migrates to v5 with one scoped (linked) project, the rest unscoped,
  and a `.bak.v4` written.
- Regression test: with the current machine registered and no project scoped,
  `pm sync`, `pm check`, `pm list`, and `pm sync --prune --yes` produce
  byte-identical behavior to v4.
- Non-interactive and unregistered-machine tests: prune and attach refuse;
  list and check succeed with a warning.
- `cargo build`, `cargo clippy`, `cargo test`, and
  `openspec validate --all --strict`.
