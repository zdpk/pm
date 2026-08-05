## Context

Config consumers currently accept a `Path` and read manifests/templates from a
filesystem tree. Default discovery searches upward from `current_exe()` and
then checks `./configs`. This works in a source checkout and some hand-built
layouts, but a GitHub release archive contains only the executable. The
planning scanner independently repeats related discovery, so project
initialization and dashboard guide availability can disagree.

The checked-in corpus is small, static, non-secret, and already required at
build time. PM also embeds selected `github/gitignore` categories, establishing
a precedent for bounded compile-time assets.

## Decisions

### D1 — True embedding is the released-binary contract

The default built-in config corpus SHALL be compiled into every PM binary. The
binary must operate from an empty working directory after its release archive
is extracted, with no sibling resource directory.

The release archive may remain binary-only. Installers may rename or relocate
the executable without changing bundled config behavior.

### D2 — Consumers use a provider, not a synthetic extracted directory

Introduce a read-only `ConfigSource` boundary with operations equivalent to:

- load the global manifest;
- load a language/framework/shared manifest;
- read a normalized declared template as bytes;
- enumerate stable bundle identity for fingerprints and diagnostics.

Production sources are `EmbeddedConfigSource` and
`FilesystemConfigSource` for an explicit remote checkout. Tests may supply an
in-memory or temporary source. Consumers SHALL NOT require extraction to disk.

This keeps the embedded source immutable, avoids temp-file lifecycle and
permission problems, and makes source choice explicit.

### D3 — Explicit remote configuration has strict precedence

When `config.json.config_repo` is present, its configured checkout is the
authority for project config commands and guide projection. Missing, malformed,
or unsafe remote files produce a scoped error. PM SHALL NOT silently combine
remote and embedded files or fall back to the embedded bundle, because that
would make the applied version ambiguous.

Without `config_repo`, the embedded source is always selected. Executable-parent
and current-directory searches are removed from production resolution.

### D4 — The build validates and bounds the corpus

The build inventory SHALL:

- accept only normalized relative paths under checked-in `configs/`;
- reject symlinks, absolute paths, parent traversal, duplicate logical paths,
  and non-regular files;
- require `configs/manifest.yaml`;
- require every manifest-declared template to exist;
- include hidden managed files such as `.npmrc`, `.dockerignore`, and
  `.vscode/*`;
- fail if the aggregate embedded corpus exceeds 2 MiB.

The generated index stores exact bytes in deterministic path order. Build
inputs emit rerun directives so changes cannot leave stale generated content.

### D5 — Preserve the public version label initially

Projects created from the embedded source continue to record
`config_version: bundled`. This change does not invent semantic bundle
versions or compare existing projects to an implicit build hash. A later
proposal may version the bundle and add a compliance check.

Internal fingerprints may include a deterministic digest of embedded paths and
bytes so the planning cache invalidates after a binary upgrade.

### D6 — Planning and project commands share source resolution

Guide availability in the project portfolio SHALL resolve the same selected
source and manifests as `pm project init|sync|check|diff`. It may project IDs
and recorded application metadata, but SHALL not expose template bodies or
claim compliance.

## Migration

No state-file migration is required. Builds after this change use the embedded
source whenever `config_repo` is absent. Existing explicit remotes remain
authoritative. Sibling `configs/` directories that were implicitly discovered
stop affecting released behavior; source-checkout tests use explicit injected
sources where filesystem mutation is required.

Documentation will call out the removed implicit discovery before release.

## Failure Isolation and Security

- Build-time path and size validation prevents arbitrary file inclusion.
- Embedded templates contain no credentials; a source scan is a release gate.
- Runtime reads are bounded by the generated index and cannot traverse the
  filesystem.
- Remote filesystem reads retain containment and regular-file checks.
- Public diagnostics identify the source kind and logical file but do not
  expose template bodies, checkout paths, remotes containing credentials, or
  raw parser errors.
- Read-only planning scans do not extract, cache, or rewrite embedded files.

## Rejected Alternatives

- **Package `configs/` beside the executable:** easy for the current tarball but
  fragile under package managers, renames, and relocated installs.
- **Keep current-directory fallback:** lets an unrelated checkout silently
  become configuration authority.
- **Extract embedded files on first run:** introduces writes, upgrade races,
  cleanup, permissions, and a second mutable copy.
- **Mix remote and embedded files:** obscures provenance and can combine
  incompatible manifest versions.
- **Embed only the global manifest:** leaves the actual templates subject to
  the same missing-resource failure.

## Verification

- Build-time tests for complete deterministic inventory, hidden files, missing
  declarations, symlinks, unsafe paths, duplicates, and the aggregate bound.
- Shared provider contract tests run against embedded and temporary filesystem
  sources.
- Command tests for init, sync, check, diff, gitignore, and update semantics.
- Planning tests proving guide availability and fingerprints use the selected
  provider.
- Release smoke tests run a packaged executable from an empty directory with
  isolated state and no network.
- A source-content check prevents credentials and private material from
  entering the embedded corpus.
