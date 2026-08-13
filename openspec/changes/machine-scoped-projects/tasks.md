## 1. Schema and identity (`src/models.rs`, `src/config.rs`)

- [ ] 1.1 Add `Config.machine_id: Option<String>` with `#[serde(default, skip_serializing_if = "Option::is_none")]` (D1).
- [ ] 1.2 Add an id generator (random, opaque, no hardware or network input) and a unit test asserting two calls differ and that no system attribute is read (D1).
- [ ] 1.3 Define `Machine { id, alias, os, hostname, registered_at, last_seen }` and add `Manifest.machines: Vec<Machine>` (D2).
- [ ] 1.4 Define `ProjectMachine { id, link: Option<String> }` and add `Project.machines: Vec<ProjectMachine>` with `#[serde(default, skip_serializing_if = "Vec::is_empty")]` (D3).
- [ ] 1.5 Add `Project::is_assigned_to(&self, machine_id) -> bool` returning `true` when membership is empty (unscoped) and `Project::owning_aliases(&Manifest)` for reporting (D3).
- [ ] 1.6 Keep `Project.link` deserializable for v4 input but stop writing it; route all reads through the current machine's `ProjectMachine.link` (D4).
- [ ] 1.7 Add `HistoryAction::Detached` and its label (D8).
- [ ] 1.8 Unit tests: an unscoped project is assigned to every id; a scoped project is assigned only to listed ids; empty membership round-trips as an omitted field.

## 2. Manifest v4 → v5 migration (`src/config.rs`)

- [ ] 2.1 Bump `MANIFEST_VERSION` to 5.
- [ ] 2.2 Implement `migrate_manifest_v4_to_v5` following the `ports.json` v1→v2 precedent: write `manifest.json.bak.v4` if absent, migrate, save, print a stderr notice.
- [ ] 2.3 Migration generates `machine_id` when missing and registers the current machine with a sanitized-hostname alias, falling back on collision or unusable hostname (Migration step 3).
- [ ] 2.4 Migration moves a project-level `link` into the current machine's membership entry and leaves every other project unscoped (D4, Migration step 4).
- [ ] 2.5 Keep the existing rejection of version ≤ 3 unchanged.
- [ ] 2.6 Tests: v4 manifest with one linked and two plain projects migrates to one scoped and two unscoped; backup written once and not overwritten on reload; v3 still rejected.

## 3. Machine registry commands (`src/commands/machine.rs`, `src/cli.rs`)

- [ ] 3.1 Add the `Machine` subcommand group to `src/cli.rs` with `ls`, `init`, `rename`, `rm`, `attach`, `detach`, `mv` and a `m` visible alias.
- [ ] 3.2 Implement `pm machine init [alias] [--new-id]`: generate the id when absent, validate alias shape and uniqueness, refuse when already registered unless `--new-id` (D9).
- [ ] 3.3 Implement `pm machine ls`: alias, OS, last-seen, assigned-project count, current-machine marker; refresh `last_seen` for the current machine only.
- [ ] 3.4 Implement `pm machine rename <old> <new>` preserving the id and all membership (D10).
- [ ] 3.5 Implement `pm machine rm <alias> [--force]`: refuse while referenced; with `--force`, strip the id from every project in one write, leaving newly-empty membership as unscoped (D10).
- [ ] 3.6 Add alias resolution helper (alias → id) with a clear unknown-alias error listing registered aliases.
- [ ] 3.7 Tests: duplicate alias refused; rename preserves membership; forced removal unscopes a project whose only machine was removed.

## 4. Membership commands (`src/commands/machine.rs`)

- [ ] 4.1 Implement `pm machine attach <project> [alias]`, defaulting to the current machine, as a manifest-only write (D6).
- [ ] 4.2 Refuse cross-machine attach when the project has no remote or is linked, with the reason and `pm sync --remotes` guidance (D7).
- [ ] 4.3 Print, for a non-current target, that the assignment applies at that machine's next `pm sync` (D6).
- [ ] 4.4 Implement `pm machine detach <project> [alias]`: current-machine detach prompts leave/trash/delete (default leave, `--yes` selects leave); remote detach is manifest-only (D8).
- [ ] 4.5 Record trash/delete outcomes as `HistoryAction::Detached`; never record `Unregistered` while the project remains in the manifest (D8).
- [ ] 4.6 Implement `pm machine mv <project> <alias>` as a single manifest write; assert no intermediate state is persisted (D6).
- [ ] 4.7 Tests: attach creates no filesystem effect; attach of an unscoped project scopes it to exactly the current machine; detach of the last machine unscopes rather than removing; `mv` is atomic.

## 5. Reconcile scoping (`src/reconcile.rs`)

- [ ] 5.1 Add `elsewhere: Vec<&Project>` to `ReconcileReport`.
- [ ] 5.2 In `classify`, partition machine-foreign projects into `elsewhere` **before** orphan, conflict, and untracked-matching rules run (D5).
- [ ] 5.3 Add the locally-present-but-unowned case: a foreign project whose convention path still exists is reported, never mutated (D8 corollary).
- [ ] 5.4 Ensure `repairable_target`, `prune_one`, and `adopt_one` cannot be reached for a foreign project.
- [ ] 5.5 Unit tests over hand-built manifests: foreign project lands only in `elsewhere`; unscoped and locally-assigned projects classify exactly as before; a foreign project with a stale local directory is reported and untouched.

## 6. `pm sync` scoping (`src/commands/sync.rs`)

- [ ] 6.1 Build the restore plan from unscoped plus locally-assigned orphans only (D5).
- [ ] 6.2 Exclude `elsewhere` from the prune plan and from `--dry-run` output.
- [ ] 6.3 Assign adopted projects to the current machine.
- [ ] 6.4 Refuse `--adopt` and `--prune` on an unregistered machine; keep plain restore available with a warning (D9).
- [ ] 6.5 Regression test: with no project scoped, `pm sync`, `pm sync --adopt --yes`, and `pm sync --prune --yes` behave identically to v4.
- [ ] 6.6 Tests: a foreign project is never cloned, never pruned, never in a dry-run plan, even with `--yes`.

## 7. `pm check` reporting (`src/commands/check.rs`)

- [ ] 7.1 Add an `elsewhere` status column value showing the owning machine alias.
- [ ] 7.2 Report a foreign project whose directory still exists locally as unowned-but-present.
- [ ] 7.3 Keep `pm check` free of filesystem and manifest writes, including the `last_seen` refresh (that belongs to `pm machine ls` only).
- [ ] 7.4 Tests: foreign project reported as `elsewhere`, not `missing-restorable`; a linked project on a non-owning machine is `elsewhere`, not `broken-link`.

## 8. `pm list` scoping (`src/commands/list.rs`, `src/cli.rs`)

- [ ] 8.1 Default `pm list` to unscoped plus locally-assigned projects.
- [ ] 8.2 Add `-A/--all-machines` and `--machine <alias>`; leave `-a/--all` (all workspaces) untouched.
- [ ] 8.3 Annotate non-local projects with their owning alias when they are shown.
- [ ] 8.4 Regenerate shell completion.
- [ ] 8.5 Tests: default listing hides foreign projects; `-a` still means all workspaces and does not reveal foreign projects; `--machine` lists another machine's set.

## 9. Working-copy commands

- [ ] 9.1 In `switch.rs`, `path.rs`, and `run.rs`, fail on a machine-foreign project with the owning alias and `pm machine attach` guidance, before any restore attempt (D12 of `path-convention` delta).
- [ ] 9.2 Ensure lazy restore on `pm sw` cannot clone a foreign project.
- [ ] 9.3 In `add.rs`, assign newly added projects to the current machine only when the manifest already uses scoping; otherwise leave unscoped so single-machine users never see membership appear.
- [ ] 9.4 Tests: `pm sw` on a foreign project fails with the alias in the message and clones nothing.

## 10. Linked projects (`src/commands/link.rs`, `src/reconcile.rs`)

- [ ] 10.1 `pm link` assigns the project to the current machine and records the target on that membership entry (D4).
- [ ] 10.2 Link drift diagnostics read the target from the current machine's entry; a project with no entry here is `elsewhere`, not broken.
- [ ] 10.3 `pm rm` and `pm ws mv` of a linked project continue to touch only the symlink and the local membership entry.
- [ ] 10.4 Tests: linking scopes the project; a linked project is `elsewhere` on other machines; cross-machine attach of a linked project is refused.

## 11. Portfolio and dashboard scoping

- [ ] 11.1 Scope `PortfolioScanner::scan_manifest` to unscoped plus locally-assigned projects at enumeration time (D12).
- [ ] 11.2 Scope the dashboard Projects API the same way; confirm foreign projects contribute to neither diagnostics nor cache fingerprints.
- [ ] 11.3 Tests: a foreign project produces no missing-descriptor diagnostics and is absent from the Projects API response; an unscoped manifest scans exactly as before.

## 12. Unregistered-machine policy

- [ ] 12.1 Add a resolver returning current-machine state: registered, unregistered, or unknown-id (D9).
- [ ] 12.2 Fail open for reads (list, check, planning, dashboard) with one warning naming `pm machine init`.
- [ ] 12.3 Fail closed for `pm machine attach|detach|mv`, `pm sync --adopt`, and `pm sync --prune`.
- [ ] 12.4 Emit the advisory duplicate-identity warning when the recorded `hostname`/`os` disagree with the current host; never block on it (D9).
- [ ] 12.5 Tests: unregistered machine lists everything with a warning, is refused for prune and attach, and can still run plain `pm sync`.

## 13. Documentation

- [ ] 13.1 README: multi-machine workflow section (register, attach, move, sync on the other machine).
- [ ] 13.2 README: replace the two-file table with the portable versus machine-local inventory from the proposal, including runtime state files (D11).
- [ ] 13.3 README: document that manifest transport is the user's responsibility and that `config.json` must not be shared.
- [ ] 13.4 Update `pm sync`, `pm list`, and `pm check` help text for the new flags and statuses.

## 14. Verification

- [ ] 14.1 `cargo build`, `cargo clippy`, `cargo test` clean.
- [ ] 14.2 `pnpm openspec:check` (`openspec validate --all --strict`) passes.
- [ ] 14.3 Manual two-machine rehearsal using `PM_CONFIG_DIR` to simulate a second machine against a shared manifest copy: attach, sync on the second config, detach, confirm no cross-deletion.
