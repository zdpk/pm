## Context

OpenSpec archive application created two current capability files with
placeholder Purpose text. Later runtime changes added `PM_CONFIG_DIR` and a
separate `pmd` default, but several requirements retained a Linux-like literal
path. The Next.js capability also retained the pre-rename language directory
`typescript` even though `configs/manifest.yaml` identifies the language as
`ts`.

A broad search-and-replace would damage historical evidence and could also
turn platform examples into incorrect universal behavior.

## Decisions

### D1 — Use semantic active-directory notation in normative requirements

Affected current requirements will use `<active-config-dir>`, defined as the
directory returned by PM's config resolver:

1. the safe expansion of `PM_CONFIG_DIR` when explicitly set;
2. otherwise the platform config root plus `pm` for the released `pm` binary;
3. otherwise the platform config root plus `pm-dev` for `pmd`.

Requirements name state files relative to that directory. Examples may show a
typical platform path only when explicitly labeled as an example.

This is documentation of existing behavior, not a migration or a promise that
all platforms use `~/.config`.

### D2 — Purpose text summarizes delivered scope only

Each Purpose section will answer what the current capability owns and what
boundary it establishes. It will not mention pending changes as though they
were delivered.

- `local-port-management` owns per-project application port classes, shared
  PostgreSQL/Redis ports, registry migration, normalized local database names,
  and environment projection.
- `bundled-templates` owns the provenance and deterministic synthesis of
  PM-managed `.gitignore` content and its integration with project commands.

Future embedding and stack-template requirements are added only when their
separate changes archive.

### D3 — Archived artifacts are byte-stable

The implementation records a pre-change digest or Git diff scope for
`openspec/changes/archive/` and verifies it is unchanged. Stale historical paths
remain visible as historical facts.

### D4 — Path checks distinguish repository paths from runtime paths

The structure check classifies path references:

- checked-in repository paths must resolve in the source tree or be a declared
  future path in an active change;
- runtime state paths must use the semantic active-directory notation unless a
  scenario explicitly tests an override/default;
- URLs, command arguments, glob patterns, and schematic placeholders are not
  treated as source-tree links.

The initial implementation may use a small allowlist for deliberate schematic
paths, but failures must name the current spec and line.

### D5 — Resolve overlapping changes by sequence, not duplicate edits

This change owns the one-line correction from
`configs/typescript/nextjs/` to `configs/ts/nextjs/`. The later stack
reconciliation owns pnpm/Docker/runtime semantics and must rebase its full
modified requirement after this change archives.

## Migration

No files outside documentation and checks migrate. Existing runtime state stays
in the directory already selected by the executable. No directory is created,
moved, copied, or renamed by this change.

## Failure Isolation and Safety

- The verification check is read-only.
- It scans only tracked current specs for correctness rules and separately
  verifies the archive subtree has no diff.
- It does not follow documentation paths outside the repository.
- Generated diagnostics show repository-relative paths and rule IDs, not user
  home or configured state paths.
- A false positive is resolved by a narrow documented classification rule, not
  by disabling all checks.

## Rejected Alternatives

- **Replace every `~/.config/pm` string repository-wide:** many are labeled
  examples or historical records, and macOS/default `pmd` behavior differs.
- **Edit archived changes to match current code:** destroys the record of what
  earlier changes proposed and validated.
- **Move `configs/ts` back to `configs/typescript`:** the manifest and current
  implementation consistently use the `ts` identifier.
- **Add new runtime path behavior in a docs cleanup:** expands risk and makes it
  impossible to tell correction from behavior change.

## Verification

- Every current spec has a non-placeholder Purpose and at least one scenario
  per requirement.
- Every checked-in path referenced as current resolves or is classified.
- Config-directory scenarios cover `PM_CONFIG_DIR`, released `pm`, and `pmd`
  semantics without writing state.
- `openspec/changes/archive/` has no diff.
- OpenSpec structure validation runs when a compatible pinned CLI is
  available; the repository-local check remains runnable without that CLI.
