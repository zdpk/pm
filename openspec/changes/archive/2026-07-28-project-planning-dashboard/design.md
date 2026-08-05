## Context

PM has three adjacent but currently disconnected models:

1. `manifest.json` and strict paths define which projects PM manages.
2. `.project.yaml`, port registries, and service registries define local runtime
   configuration and observed process state.
3. repository documents and OpenSpec describe product intent and planned
   changes.

The existing embedded dashboard projects only the second model. Its Hyper
handler serves one embedded React/Vite SPA and a versioned `/api/dashboard`
process read model. The client polls that API every five seconds. It does not
read the manifest, project configuration, product documents, or OpenSpec.

An audit of the seven currently managed projects found partial adoption:

- five have `.project.yaml`;
- two have an OpenSpec tree;
- PRDs exist under several unrelated names and paths;
- all seven are untracked by the repo-spec registry;
- no project is currently enabled for central config-version checking;
- at the start of this change, several `.project.yaml` files contained
  `primary: true` even though the typed Rust `ServiceDef` did not yet represent
  it; this change closes that gap;
- PM's old root PRD, stack documentation, templates, and current runtime rules
  contain known drift.

OpenSpec is a good change-planning source but does not own portfolio metadata
such as project lifecycle or the canonical PRD. Its executable is also not
currently available on the machine running PM, so it cannot be a hard runtime
dependency.

## Goals / Non-Goals

**Goals:**

- establish explicit, non-overlapping sources of truth for product, technical,
  planning, and delivery data;
- provide a safe repo-local product descriptor and PRD convention;
- aggregate every manifest project into a provider-neutral portfolio read model;
- support repo-local OpenSpec through a filesystem adapter with optional CLI
  validation enrichment;
- add a read-only Projects experience to the existing embedded dashboard;
- preserve the process dashboard contract, loopback deployment, and safety
  model;
- document adoption, operation, caching, failure isolation, security,
  troubleshooting, testing, and rollout.

**Non-Goals:**

- a browser editor for Markdown, YAML, or OpenSpec;
- dashboard lifecycle mutations;
- a central planning database or mandatory OpenSpec Store;
- automatic PRD relocation or OpenSpec archive;
- Git, CI, release, issue-tracker, owner, priority, or schedule integration in
  version 1;
- a portfolio-wide completion percentage;
- fixing all current stack-guide drift inside this change.

## Decisions

### D1 — PM owns the portfolio read model, not the planning documents

Each state has one authority:

| State | Authority |
|---|---|
| Managed-project membership, workspace, directory, tags | `manifest.json` |
| Machine-local base root and daemon settings | `config.json` |
| Language, framework, and service execution | `.project.yaml` |
| Product identity, kind, lifecycle, and document pointers | `.pm/product.yaml` |
| Durable product direction and success criteria | referenced PRD |
| Current behavioral contract | `openspec/specs/` |
| Change proposal, design, and implementation checklist | `openspec/changes/` |
| Implemented, tested, merged, and released state | Git, CI, and release system |
| Dashboard values | disposable projection of the above |

The manifest's `Project.proj` remains a cache of technical metadata, not a
product authority. `RepoSpecMetadata` remains an applied-template record, not an
OpenSpec requirement version.

**Why:** copying PRD or task content into the manifest creates two writable
truths and makes cross-machine synchronization harder. A normalized read model
provides stable UI and API semantics without taking ownership away from Git.

### D2 — Product metadata lives in `.pm/product.yaml`

Version 1 is:

```yaml
schema_version: 1
name: PM
kind: tool
summary: Portable project registry, local development orchestrator, and project planning portfolio.
status: active
stage: build
prd: docs/product/PRD.md

planning:
  provider: openspec
  root: openspec
```

The v1 enums are:

- `kind`: `application`, `service`, `library`, `tool`;
- `status`: `active`, `paused`, `archived`;
- `stage`: `discovery`, `planning`, `build`, `operate`, `sunset`;
- `planning.provider`: `openspec`.

`schema_version`, `name`, `kind`, `summary`, `status`, `stage`, and `prd` are
required. `planning` is optional so adoption can be incremental.
`planning.root` defaults to `openspec`.

The Rust input type will reject unknown fields. Descriptor size is limited to
64 KiB; name to 120 Unicode scalar values; summary to 500. Paths must be
non-empty, repository-relative, contain no parent component, and remain inside
the effective project root after canonical resolution.

**Why not `.project.yaml`:** that file is a typed, PM-managed technical
configuration that is deserialized and serialized during sync. Unknown fields
are not preserved. Separating product metadata avoids accidental loss and keeps
runtime configuration independent from product governance.

### D3 — Existing PRDs are adopted by pointer, not moved

New product projects default to `docs/product/PRD.md`. Adoption may point at an
existing safe repository-relative Markdown file. PM returns only the relative
path, presence state, and modification time in version 1; it does not return or
render the PRD body.

If multiple likely PRDs exist, non-interactive bootstrap requires an explicit
`--prd`. PM never chooses one and moves files silently.

**Why:** the current repositories already have meaningful document history
under different paths. Preserving Git history matters more than immediate path
uniformity.

### D4 — Effective roots reuse PM's managed and linked-project semantics

The scanner starts from manifest projects; it never discovers or adopts
untracked directories.

- A normal project is readable only when its convention path is a real
  directory and not an unexpected symlink.
- A linked project is readable only when `Project.link` exists, the convention
  path is a symlink, the resolved target equals the recorded canonical target,
  and that target exists as a directory.
- Missing, broken, drifted, replaced, or unexpected links yield a project-level
  diagnostic and are not scanned.
- Descendant paths are joined to the effective root, canonicalized when they
  exist, and checked for containment again. A descendant symlink cannot escape
  the root.

**Why:** a manifest link is the only explicit authorization to inspect an
external target. Trusting an arbitrary convention-path symlink would weaken the
existing reconcile boundary.

### D5 — The Rust domain model is provider-neutral

The proposed module boundary is:

```text
src/planning/
├── mod.rs
├── config.rs       # ProductConfig parsing and validation
├── model.rs        # normalized public read model
├── root.rs         # effective managed/linked root
├── scanner.rs      # manifest inventory and error isolation
├── openspec.rs     # planning provider adapter
└── cache.rs        # fingerprints and last-known-good snapshots

src/commands/planning.rs
src/commands/proxy/dashboard_projects.rs
```

Key types:

- `ProductConfigV1`: versioned repository input;
- `PlanningProvider`: adapter interface;
- `ProjectPortfolioSnapshot`: `/api/projects` representation;
- `ProjectPortfolioEntry`: one manifest project's projection;
- `TechnicalProfileSummary`: project and service-level stack data;
- `PlanningSummary`: provider health, specs, changes, and archive counts;
- `ChangeSummary`: artifact readiness, tasks, validation, and freshness;
- `Diagnostic`: stable code, severity, and sanitized message.

The public schema does not serialize provider-native objects. Korion-like
polyglot projects are represented with a project default plus service-level
frameworks rather than flattened into one stack string. The projects handler is
a sibling of the existing `src/commands/proxy/dashboard.rs`; it does not require
renaming that file into a directory module.

### D6 — `.project.yaml` remains the technical source

A valid `.project.yaml` supplies language, framework, config version, includes,
and a safe service projection. The version 1 service DTO is allowlisted to
service ID, project-relative directory, typed language, effective framework,
port kind, and typed primary-presentation flag. It never includes `dev_cmd`,
the reserved `path`, or an unknown YAML field.

`ServiceDef` includes optional typed `language` and `primary` fields. Existing
files without the fields remain valid, and the scanner projects only the typed
values rather than inferring primary status from unknown YAML data.

When `.project.yaml` is absent, `Project.proj` may be shown as a labeled
`manifest_cache` fallback. Neither config version nor repo-spec metadata is
proof of current standards compliance. PM will not show a compliance badge
until the stack standards and templates have been reconciled and a real check
exists.

### D7 — Repo-local OpenSpec is the first adapter

The baseline filesystem adapter recognizes:

```text
<planning-root>/
├── config.yaml
├── specs/<capability>/spec.md
└── changes/
    ├── <change-id>/
    │   ├── .openspec.yaml
    │   ├── proposal.md
    │   ├── design.md
    │   ├── tasks.md
    │   └── specs/<capability>/spec.md
    └── archive/<dated-change-id>/...
```

Hidden directories, symlinked change directories, and `archive/` are excluded
from the active-change set. The adapter returns identifiers, artifact presence,
task counts, validation state, and modification times. Version 1 does not return
artifact bodies. It reads supported `.openspec.yaml` metadata, including
`skip_specs: true`; a provider-declared skipped specs stage is not reported as a
missing delta.

Provider resolution is explicit-first:

1. valid descriptor with `planning` → configured provider;
2. valid descriptor without `planning` → intentionally not configured, with no
   provider inference;
3. absent descriptor plus recognizable `<project>/openspec/` → read-only
   inferred provider;
4. invalid descriptor → diagnostic, with no inference fallback.

For the filesystem baseline, schema resolution follows change
`.openspec.yaml`, project `openspec/config.yaml`, then `spec-driven`. Version 1
derives readiness only for `spec-driven`: proposal, design, and tasks are
required, and delta specs are required unless `skip_specs: true`. Unsupported
custom schemas remain visible but have no readiness or archive-candidate
derivation.

Task parsing counts CommonMark-style list items outside fenced code blocks:

```text
- [ ] pending
- [x] complete
- [X] complete
```

Other bracket forms are ignored. Zero recognized tasks means `no_tasks`, not
zero or one hundred percent completion.

The filesystem adapter works without an OpenSpec executable. If a compatible
binary is present, a separate bounded enrichment job may use these fixed
command shapes:

```text
openspec list --changes --json
openspec list --specs --json
openspec status --change <change-id> --json
openspec validate <change-id> --type change --strict --json --no-interactive
```

The change ID remains one process argument. PM:

- never invokes `npx` or downloads a tool while serving a request;
- invokes no shell;
- sets the project working directory and null stdin;
- sets `OPENSPEC_TELEMETRY=0`;
- bounds stdout/stderr to 2 MiB;
- applies a two-second command timeout and a small concurrency limit;
- sanitizes all failures into diagnostics;
- does not return raw stdout or stderr.

OpenSpec Stores remain out of scope for version 1.

### D8 — Progress dimensions remain separate

Each change exposes:

1. **Planning:** presence/readiness of proposal, design, tasks, and delta specs.
2. **Delivery:** exact completed and total task counts.
3. **Quality:** `valid`, `invalid`, or `unavailable` OpenSpec validation.
4. **Freshness:** latest source-file modification time, clearly labeled as such.

Derived states are deliberately narrow:

- delivery: `no_tasks`, `not_started`, `in_progress`, or `tasks_complete`;
- `archive_candidate: true` only when required artifacts are ready, respecting
  a provider-declared artifact skip such as `skip_specs: true`, at least one
  task exists and all are complete, and validation is `valid`.

If validation is unavailable, the UI may say “Tasks complete; validation
unavailable” but not “Ready to archive.” Task completion never claims that code
is tested, merged, deployed, or released. Task counts are not summed into a
project or portfolio percentage.

### D9 — `/api/projects` is a separate versioned read model

The existing `/api/dashboard` schema version 1 remains process-only.
`GET /api/projects` and `HEAD /api/projects` use an independent schema:

```json
{
  "schema_version": 1,
  "generated_at": "2026-07-27T15:00:00Z",
  "stale": false,
  "summary": {
    "project_count": 7,
    "configured_count": 4,
    "active_change_count": 10,
    "attention_count": 2
  },
  "projects": [],
  "diagnostics": []
}
```

Each project includes stable workspace/project identity, availability, product,
PRD, technical profile, planning summary, freshness, and structured
diagnostics.

Top-level, project, and nested DTOs use closed versioned allowlists. The response
omits:

- absolute paths and link targets;
- Git remote URLs;
- descriptor or Markdown bodies;
- task text;
- manifest notes and tags;
- service commands and arguments;
- environment values and credentials;
- logs and raw parser/subprocess errors.

GET/HEAD are allowed and successful responses use `Cache-Control: no-store`.
Mutation methods return 405 with `Allow: GET, HEAD`.
The endpoint uses the existing dashboard host matching, CSP, `nosniff`,
no-referrer, and loopback-only listener.

### D10 — Project scans have their own incremental cache

The five-second process loop never triggers a planning scan.

Project caching uses:

- a 30-second portfolio TTL;
- single-flight refresh;
- project fingerprints covering product descriptor, `.project.yaml`, PRD
  metadata, OpenSpec directory membership, and recognized artifact metadata;
- project-level invalidation so one task edit does not reparse every repository;
- blocking filesystem and subprocess work outside the proxy listener's async
  request path;
- the last-known-good snapshot when a global refresh fails.

The Projects UI polls only while visible, no more often than every 30 seconds.
Manual refresh requests immediate revalidation but coalesces with an in-flight
scan. A stale response carries `stale: true`, its original generation time, and
a sanitized top-level diagnostic.

Recognized YAML and Markdown reads are bounded. `openspec/config.yaml` is
limited to 128 KiB, each `.openspec.yaml` to 64 KiB, Markdown artifacts to
2 MiB each, and task parsing to 10,000 recognized items per tasks file.
Oversized input is isolated to its source.

### D11 — One source failure cannot hide the portfolio

Diagnostics are attached at the narrowest scope:

- global: manifest unavailable or cache refresh failure;
- project: root, descriptor, or technical-profile failure;
- provider: OpenSpec root or optional CLI failure;
- change/artifact: malformed, unreadable, or oversized artifact.

An individual failure still yields HTTP 200 and all healthy projects. A global
manifest failure returns the last-known-good snapshot as stale. With no cached
snapshot, PM returns a sanitized HTTP 500.

Diagnostics have stable codes and `info`, `warning`, or `error` severity. Local
logs may contain a resolved path for diagnosis; the API may not.

### D12 — Projects is another view in the embedded SPA

The existing React/Vite application gains top-level `Processes` and `Projects`
navigation. It remains compiled and embedded through `include_bytes!`; no
Axum/Next server or new stable TCP port is created.

Version 1 uses hash-based view state (`#/processes`,
`#/projects`, `#/projects/<workspace>/<project>`) so the Rust server can keep
its exact `/` route without adding SPA history fallbacks or React Router.

The overview shows every manifest project, summary, lifecycle, stack state, PRD
state, active changes, exact task ratios, freshness, and attention diagnostics.
The detail view separates:

- Product brief;
- Stack and standards;
- Active changes;
- Current specs;
- Archived changes.

Statuses use text and do not rely on color. Loading, empty, stale, and partial
error states are required. No view exposes edit, task-toggle, archive, shell,
project-registration, or process-lifecycle controls.

### D13 — Planning has an explicit CLI workflow

Planning is provider-neutral and therefore receives a top-level command group
rather than expanding the existing config-template-focused `pm project` group:

```text
pm planning init [@workspace/project] [--name <name>] [--kind <kind>]
                 [--summary <text>] [--status <status>] [--stage <stage>]
                 [--prd <path>] [--planning-root <path>] [--dry-run]
pm planning status [@workspace/project] [--all] [--json]
pm planning check [@workspace/project] [--all] [--strict] [--json]
```

`planning init`:

- defaults to the registered current-directory project;
- refuses to overwrite an existing descriptor;
- defaults name from the manifest, status to `active`, and stage to `planning`;
- prompts for missing product values interactively and requires `--kind` plus
  `--summary` without a TTY;
- preserves an existing PRD and records only its pointer;
- requires `--prd` non-interactively when candidates are ambiguous;
- previews every created file under `--dry-run`;
- can adopt an existing recognizable safe OpenSpec root through
  `--planning-root` but never rewrites or archives it;
- does not invoke `openspec init` implicitly.

`planning status` projects the same normalized model as the API.
`planning check` is read-only. `--strict` converts invalid descriptors, unsafe
paths, malformed planning data, or failed validation into a non-zero CI result;
missing optional adoption remains a warning until a later policy change.

### D14 — OpenSpec config connects process rules without copying state

The repository-level `openspec/config.yaml` names the current sources of truth
and adds artifact-specific rules for safety, compatibility, operations, and
verification. Long stack standards are referenced from stable repo-local paths
instead of copied into the 50 KiB OpenSpec context.

PM may later materialize versioned, managed stack-standard documents into
projects. It must not claim current compliance until:

- the Axum standard matches shared Postgres/Redis and PM port injection;
- the Next.js templates consistently use the chosen pnpm/Turbopack convention;
- bundled config packaging works for released binaries;
- a future versioned standards check can verify recorded application.

### D15 — Build and release keep the embedded-asset contract

`cargo build` embeds the existing committed `dashboard-ui/dist` files; it does
not build the frontend first. Maintainer and release flows must run the
dashboard build and verify that committed assets match source.

Required implementation verification:

```text
git diff --check
make dashboard-verify
cargo fmt --check
cargo test
cargo clippy -- -D warnings
make governance-verify
```

Repository governance pins `@fission-ai/openspec@1.6.0` in the root tooling
manifest and lockfile and runs strict validation with telemetry disabled. The
runtime adapter remains optional and uses only a trusted executable on the
daemon `PATH`. Tests use an isolated `PM_CONFIG_DIR`, temporary base root, and
OS-selected port zero for ephemeral listeners.

## Security and Privacy

The dashboard is read-only but loopback is not an authentication boundary.
Other local processes can connect, and explicitly configured Tailnet hosts may
forward requests. Therefore version 1 deliberately exposes metadata rather than
document bodies.

Security invariants:

- exact dashboard-host matching; no wildcard trust;
- no CORS expansion;
- no arbitrary file endpoint or Markdown HTML rendering;
- containment checks after symlink resolution;
- no raw remotes, commands, environment values, logs, or parser output;
- fixed subprocess executable and arguments without a shell;
- bounded input, output, task count, duration, and concurrency;
- repository values serialized as data and rendered as text;
- read paths never call state loaders that create missing files.

## Operations

Normal operating checks after implementation:

```text
pm proxy status
pm check
pm planning check --all
pm project check --all
pm ports check --all
```

Bounded aggregate planning logs cover scan duration, projects and changes,
cache hit/miss/shared state, diagnostic severity and code counts, and optional
CLI failure codes. Code counts and lengths are capped. Logs contain no project
identifier, path, source content, diagnostic message, credential, or raw error,
and scans use the active PM config directory rather than assuming
`~/.config/pm`.

No new metrics server, database, filesystem watcher, or stable port is required
for version 1.

## Risks / Trade-offs

- **[Checkboxes are mistaken for delivery truth]** → Keep planning, delivery,
  validation, and freshness separate; require valid quality before setting
  `archive_candidate`.
- **[Repo scans make the proxy slow]** → Separate TTL, fingerprints,
  single-flight background work, bounded reads, and last-known-good cache.
- **[A linked repo escapes the workspace]** → Inspect only a healthy target
  explicitly recorded by manifest link metadata; recheck descendant
  containment.
- **[OpenSpec format or JSON changes]** → Keep a small filesystem baseline,
  normalize behind an adapter, and treat CLI output as optional enrichment with
  fixture contract tests.
- **[Two project metadata files confuse users]** → Document a strict boundary:
  `.project.yaml` executes; `.pm/product.yaml` describes.
- **[Guide badges legitimize stale standards]** → Show availability and recorded
  version only; delay compliance claims until standards and checks are repaired.
- **[Hash navigation limits normal URLs]** → Accepted for the additive,
  routerless first release; history routing can be a later isolated change.
- **[PRD and active change links drift after archive]** → Stable docs link to
  current capability specs and `docs/project-planning.md`; active change paths
  are only work-tracking references.

## Migration Plan

1. Land the durable PRD, planning guide, descriptor/config conventions, and
   OpenSpec delta specs.
2. Implement descriptor parsing, effective-root resolution, filesystem adapter,
   diagnostics, and fixtures without changing the dashboard.
3. Add cache and `/api/projects`, preserving `/api/dashboard` version 1.
4. Add Projects UI and embedded-asset contract tests.
5. Add `pm planning init/status/check`.
6. Adopt current repositories incrementally by pointer; do not move documents.
7. Reconcile stack standards in separate changes before showing compliance.
8. Enable strict planning checks in CI only after intended projects are adopted.
9. Archive this change, merge its deltas into current specs, and replace
   work-tracking references with stable current-spec links.

No manifest or `config.json` migration is required. Projects without the new
descriptor or OpenSpec remain valid and visible with explicit unconfigured
states.

## Resolved Decisions

- Repo-local OpenSpec precedes Stores.
- The dashboard remains read-only.
- The portfolio API is separate from the process API.
- Product metadata is not added to `.project.yaml`.
- File scanning is the required baseline; CLI validation is optional.
- Progress dimensions are not combined.
- A completed checklist without valid validation is not an archive candidate.
- The OpenSpec CLI is optional for visibility but successful validation is
  intentionally required for an archive-candidate claim.
