## Why

PM calls its checked-in `configs/` tree "bundled", but the released executable
does not currently contain that tree. Runtime discovery searches parent
directories beside the executable and then `./configs`, while GitHub release
archives contain only the executable. A downloaded release can therefore run
the core CLI but fail project initialization, synchronization, or stack-guide
projection unless the user separately supplies a config repository.

That is an ambiguous release contract and makes behavior depend on the
invocation directory. The release must either package the config tree beside
the executable or make the word "bundled" literal.

## Decision

Embed the immutable bundled config corpus into both `pm` and `pmd` at build
time. An explicitly configured remote config repository remains an override.
The released binary SHALL NOT depend on a sibling or current-working-directory
`configs/` tree.

Packaging files beside the executable was considered but rejected because
installers commonly relocate the executable without preserving adjacent
resources, and PM's portable single-binary behavior would still depend on
layout-specific discovery.

## What Changes

- Add a build-time inventory for `configs/manifest.yaml`, shared manifests,
  language/framework manifests, and every declared template.
- Generate a bounded, immutable embedded bundle addressed by normalized
  repository-relative config paths.
- Introduce one read-only config-source abstraction used by project init,
  sync/check/diff, guide availability, and planning fingerprints.
- Preserve explicit remote config repository precedence. A configured but
  invalid remote fails explicitly instead of silently falling back.
- Remove released-runtime discovery from executable parents and the current
  working directory.
- Keep `config_version: bundled` backward compatible for the first embedded
  format; bundle identity and build provenance remain internal until a
  versioned public contract is proposed.
- Add release smoke tests that execute a packaged binary from an empty
  directory with an isolated `PM_CONFIG_DIR`.

## Capabilities

### Modified Capabilities

- `bundled-templates`: a released PM executable has an actual immutable bundled
  config source and all consumers resolve it consistently.

### New Capabilities

- None.

## Source-of-Truth Boundaries

- Checked-in `configs/` is the source used at compile time.
- Embedded bytes are the immutable default in a built executable.
- `config.json.config_repo` is an explicit alternative authority and takes
  precedence when configured.
- Generated project files remain project-owned or PM-managed according to each
  manifest strategy; PM does not extract a writable copy of the bundle.
- The current working directory is never an implicit config authority.

## Impact

- `build.rs` or a dedicated build helper and generated embedded assets.
- Config manifest/template readers in `src/project.rs` and template helpers.
- Project planning technical-guide discovery and cache fingerprints.
- Release and installation tests for all supported targets.
- Cargo package metadata so source-package builds contain the compile-time
  config inputs.

## Non-Goals

- Embedding a remote config repository or user secrets.
- Making the embedded corpus writable or updating it without a binary upgrade.
- Falling back from a broken explicit remote to bundled content without
  telling the user.
- Changing per-file merge/managed/template strategies.
- Adding arbitrary filesystem config search paths or environment-based local
  template overlays.
- Solving Axum/Next content drift; `reconcile-axum-next-stack` owns those
  template changes.
