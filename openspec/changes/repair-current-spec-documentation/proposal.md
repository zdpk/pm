## Why

The current capability specifications are the normative description of
delivered PM behavior, but several active documents still carry archive-time
placeholders or path literals that are narrower than the implementation:

- `bundled-templates` and `local-port-management` still have `TBD` Purpose
  sections;
- state-file requirements assume `~/.config/pm` even though
  `PM_CONFIG_DIR`, platform config roots, and the `pmd` default select other
  active config directories;
- the current Next.js requirement names `configs/typescript/nextjs/`, while
  the checked-in language ID and directory are `ts` and
  `configs/ts/nextjs/`.

These are current-spec defects, not reasons to rewrite historical change
artifacts.

## What Changes

- Replace every placeholder Purpose in `openspec/specs/` with a concise
  description derived from the capability's delivered requirements.
- Define `<active-config-dir>` once per affected capability and update current
  state-file requirements to use the runtime-resolved directory.
- Correct the current Next.js config path to `configs/ts/nextjs/`.
- Audit all current spec paths, commands, and relative documentation links
  against checked-in source and current CLI help.
- Add a lightweight current-spec structure check for placeholder Purpose text,
  missing requirement scenarios, invalid repository-relative paths, and
  accidental edits under `openspec/changes/archive/`.

## Capabilities

### Modified Capabilities

- `bundled-templates`: replace the placeholder Purpose and correct current
  template-documentation framing.
- `local-port-management`: replace the placeholder Purpose and describe
  `ports.json` under the active PM config directory.
- `local-dev-orchestrator`: describe daemon/log paths under the active PM
  config directory and correct the Next.js bundled path.

### New Capabilities

- None.

## Source-of-Truth Boundaries

- `openspec/specs/` is current normative behavior.
- `src/config.rs` and current CLI behavior are evidence for active config
  directory resolution; this documentation-only change does not redefine them.
- Checked-in `configs/manifest.yaml` and its language IDs are evidence for
  bundled config paths.
- `openspec/changes/archive/` is immutable historical evidence and is excluded
  from cleanup even when it contains old paths or prose.

## Impact

- Current capability specs and stable documentation links.
- A documentation/structure verification script or CI step.
- No executable behavior, state schema, project file, or release artifact
  changes.

## Sequencing

This cleanup should archive before `reconcile-axum-next-stack`. The stack change
then rebases its expanded Next.js requirement on the corrected
`configs/ts/nextjs/` baseline. The two changes SHALL NOT independently edit the
same current requirement in one merge.

## Non-Goals

- Rewriting, reformatting, or "correcting" any archived proposal, design, task
  list, or delta spec.
- Changing how `config_dir()` resolves `PM_CONFIG_DIR`, platform defaults, or
  the `pmd` suffix.
- Moving files in the checked-in `configs/` tree.
- Implementing Axum/Next stack reconciliation or bundled-config embedding.
- Turning examples in historical records into current normative contracts.
