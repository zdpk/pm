# Project Planning, Governance, and Portfolio Dashboard

## Status

This document is the durable implementation, configuration, and operations
guide for PM's project-planning model and portfolio dashboard.

As of 2026-07-28:

- **Implemented:** strict `.pm/product.yaml` version 1 parsing, managed/linked
  root safety, typed service `language` and `primary`, provider-neutral project
  scanning, the read-only OpenSpec filesystem adapter, project-level
  fingerprints, a 30-second single-flight cache, `GET`/`HEAD /api/projects`,
  embedded Projects overview/detail views, and `pm planning init|status|check`.
- **Operational baseline:** the existing Processes dashboard remains the
  default route and keeps its independent five-second polling. Projects uses
  the same loopback proxy and embedded asset set, so it adds no listener or
  stable port.
- **Validation enrichment:** a compatible OpenSpec CLI is invoked through a
  bounded, fixed-argument adapter when installed. Missing or incompatible
  tooling preserves filesystem-derived planning and task data, reports
  validation as `unavailable`, and never produces an archive-ready claim.
- **Pinned governance tool:** repository checks use
  `@fission-ai/openspec@1.6.0` from the root `package.json` and
  `pnpm-lock.yaml`. PM's runtime adapter still invokes only a trusted
  `openspec` on the daemon's `PATH`; it never discovers and executes a managed
  project's dependency tree.
- **Operational hardening:** recognized content reads are root-anchored,
  OpenSpec trees have aggregate entry and byte budgets, scan logs are bounded
  and sanitized, command no-write behavior is regression-tested, and a
  loopback integration test uses an OS-selected ephemeral port.
- **Tracked follow-ups:** active changes
  `reconcile-axum-next-stack`, `embed-bundled-configs`, and
  `repair-current-spec-documentation` own the stack, released-config, and
  current-spec cleanup work. They are proposals, not version 1 compliance
  claims.

## Purpose

PM already answers:

- Which repositories do I manage?
- Where should they live?
- Which local services and ports are active?
- Which routes and shared infrastructure are healthy?

Project planning extends that model to answer:

- What is each project or product?
- Where is its current PRD?
- Which technical stack and PM standards apply?
- Which OpenSpec changes are active?
- Which planning artifacts, tasks, and validations are complete?
- Which projects have missing, invalid, stale, or unsafe configuration?

The dashboard is an observer. Product and planning data remain versioned in each
repository.

## Source-of-Truth Map

| State | Authority | Notes |
|---|---|---|
| Managed project membership | PM `manifest.json` | Portable desired state |
| Workspace and project path | strict path convention + manifest link metadata | Filesystem is observed state |
| Machine-local daemon and proxy configuration | PM `config.json` | Includes `base_root` and `dev` settings |
| Language, framework, config version, services | `.project.yaml` | Technical execution profile |
| Product identity and lifecycle | `.pm/product.yaml` | Versioned, repo-local descriptor |
| Product problem, goals, success criteria | descriptor's PRD path | Default for new projects: `docs/product/PRD.md` |
| Current behavioral requirements | `openspec/specs/` | Capability truth |
| Planned change, design, tasks | `openspec/changes/` | Active delivery intent |
| Completed change history | `openspec/changes/archive/` | Never counted as active work |
| Merged/tested/released state | Git, CI, release system | Not inferred from OpenSpec tasks |
| Dashboard and API | disposable read model | Never a writable authority |

Two similarly named version systems must remain distinct:

- `Project.repo_spec` records which repository initialization/template standard
  was applied.
- OpenSpec records product capability requirements and change plans.

Neither one substitutes for the other.

## Repository Layout

The target layout for an adopted project is:

```text
<project>/
├── .project.yaml
├── .pm/
│   └── product.yaml
├── docs/
│   └── product/
│       └── PRD.md
└── openspec/
    ├── config.yaml
    ├── specs/
    │   └── <capability>/spec.md
    └── changes/
        ├── <active-change>/
        │   ├── .openspec.yaml
        │   ├── proposal.md
        │   ├── design.md
        │   ├── tasks.md
        │   └── specs/<capability>/spec.md
        └── archive/
```

Existing projects do not need to move a PRD to adopt planning. The product
descriptor may point at an existing safe repository-relative Markdown file.

## Product Descriptor

### Schema version 1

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

| Field | Required | Values / meaning |
|---|---:|---|
| `schema_version` | yes | `1` |
| `name` | yes | Human display name, maximum 120 Unicode scalar values |
| `kind` | yes | `application`, `service`, `library`, `tool` |
| `summary` | yes | Short product description, maximum 500 Unicode scalar values |
| `status` | yes | `active`, `paused`, `archived` |
| `stage` | yes | `discovery`, `planning`, `build`, `operate`, `sunset` |
| `prd` | yes | Safe project-relative Markdown path |
| `planning` | no | Omit while planning has not been adopted |
| `planning.provider` | with `planning` | Version 1 supports `openspec` |
| `planning.root` | no | Safe project-relative path; defaults to `openspec` |

The YAML file is limited to 64 KiB and rejects unknown fields. This makes typos
visible and prevents a future read/write cycle from silently deleting
unrecognized governance data.

### Why product metadata is not in `.project.yaml`

`.project.yaml` is a typed technical file managed by the existing project config
workflow. PM deserializes and later serializes its `ProjConfig` and `ServiceDef`
types. Fields not represented in those Rust types are not preserved.

Some repositories already contained `primary: true` before PM modeled it. The
planning implementation has now promoted service `language` and `primary` to
the typed schema, preserving existing files during reserialization. Product
metadata remains separate because it has a different lifecycle and authority.

## PRD Contract

The PRD contains durable product direction:

- problem and target users;
- product principles;
- goals and non-goals;
- core capabilities;
- success criteria;
- durable policy decisions.

It does not duplicate an active implementation checklist. When product direction
changes, update the PRD and create a corresponding OpenSpec change. When only
implementation changes, OpenSpec is normally sufficient.

Version 1 of `/api/projects` exposes only:

- the PRD's repository-relative path;
- `present`, `missing`, or invalid state;
- source modification time.

It does not serve or render the PRD body.

## Project Root and Path Security

### Managed project

A normal project can be scanned only when its strict convention path is an
existing real directory and is not an unexpected symlink.

### Linked project

A linked project can be scanned only when all of the following are true:

1. `Project.link` records a canonical target.
2. The convention path is a symlink.
3. The symlink resolves to the recorded target.
4. The target exists as a directory.

`broken-link`, `link-drift`, `link-replaced-by-dir`, `unexpected-symlink`, and
missing states produce diagnostics and stop repository scanning for that
project.

### Descendant paths

`prd` and `planning.root`:

- must be non-empty relative paths;
- cannot contain an absolute prefix or `..`;
- are joined to the effective root;
- are canonicalized when present;
- are checked again for containment.

A nested symlink that resolves outside the effective root is rejected. PM never
follows an arbitrary repository path simply because it is named in YAML.

Recognized descriptor, technical-profile, OpenSpec metadata, Markdown, task,
and PRD-metadata reads do not reopen a path after a containment decision. On
Unix, PM resolves safe in-root symlinks, opens the effective root, and walks the
canonical relative path with no-follow `openat` operations. The bytes and
timestamp come from that opened file descriptor, so a rename or symlink swap
cannot redirect a recognized content read outside the approved root on those
daemon targets. The non-Unix fallback opens the resolved path and immediately
revalidates containment, failing closed when drift is detected.

`pm planning init` applies the same containment check to both explicit and
default PRD targets. File creation is anchored to an open project-root
directory descriptor; every parent is opened with no-follow directory flags,
and leaf files use exclusive creation. The product descriptor is reserved
first, and is removed if creation of a new PRD fails. This prevents a
concurrent init or descendant-symlink swap from redirecting a write or leaving
an orphan PRD.

## Technical Profile and Standards

`.project.yaml` remains the technical source:

```yaml
language: rust
framework: axum
config_version: local
includes: []

services:
  back:
    language: rust
    framework: axum
    dir: .
    port_kind: backend
  front:
    language: ts
    framework: nextjs
    dir: apps/web
    port_kind: frontend
    primary: true
```

The `language` and `primary` service fields are typed optional fields. Existing
files that omit them remain backward compatible.

The version 1 technical projection is limited to:

- project language and framework;
- config version and its source;
- service ID;
- project-relative service directory;
- service language and effective framework;
- port kind;
- typed optional primary flag;
- available guide ID and recorded repo-spec ID/version.

It must not contain:

- `dev_cmd`;
- the reserved service `path`;
- environment values;
- command arguments;
- absolute service paths;
- raw Git remotes;
- credentials.

An available guide or recorded repo-spec is not proof of compliance. PM must
run a versioned check before showing a compliance claim.

## OpenSpec Operating Model

### Artifact roles

| Artifact | Role |
|---|---|
| `openspec/config.yaml` | Project context and per-artifact rules |
| `openspec/specs/<capability>/spec.md` | Current normative behavior |
| `proposal.md` | Why the change exists and what it affects |
| `design.md` | Technical decisions, alternatives, risks, and migration |
| `tasks.md` | Implementation-sized checklist |
| change `specs/**/spec.md` | Added, modified, or removed requirements |
| `changes/archive/` | Completed historical changes |

Repo-local OpenSpec is the first provider. OpenSpec Stores are not a version 1
portfolio authority.

### Provider resolution precedence

Planning configuration is resolved deterministically:

1. A valid product descriptor with `planning` selects that explicit provider
   and root.
2. A valid product descriptor without `planning` is intentionally
   `not_configured`; PM does not infer or inspect an `openspec/` directory.
3. Only when the product descriptor is absent may a recognizable
   `<project>/openspec/` tree be observed as read-only `inferred` planning.
4. An invalid descriptor produces its own diagnostic and does not fall through
   to inference.

Inference never creates or changes a descriptor. It exists only to make legacy
planning work visible before explicit adoption.

### Daily workflow

```text
Durable product direction changes
  → update PRD
  → create or update OpenSpec change

Implementation work
  → proposal
  → specs and design
  → tasks
  → implement and verify
  → validate
  → review and archive

Technical config drift
  → pm project check --all

Project path drift
  → pm check

Port and listener drift
  → pm ports check --all
```

Archived task lists are delivery history and are never active progress.

### Filesystem adapter

The required baseline reads known OpenSpec paths directly. It works when the
`openspec` executable is missing.

It recognizes direct active change children, current specs, archived changes,
standard artifacts, delta specs, and the supported `.openspec.yaml` metadata
needed to interpret the change. In particular, `skip_specs: true` means that
delta specs are intentionally skipped rather than missing. It does not follow
symlinked change directories or expose artifact bodies.

The filesystem baseline resolves a change schema from `.openspec.yaml`, then
`openspec/config.yaml`, then the OpenSpec default `spec-driven`. Version 1
derives readiness only for `spec-driven`: `proposal.md`, `design.md`, and
`tasks.md` are required, and at least one delta spec is required unless
`skip_specs: true`. A custom or unsupported schema remains visible with an
`unsupported_schema` diagnostic but receives no readiness or archive-candidate
claim.

`openspec/config.yaml` reads are limited to 128 KiB and each `.openspec.yaml`
to 64 KiB. Oversized or malformed metadata is isolated to its provider or
change. Markdown artifacts are limited to 2 MiB and task lists to 10,000
recognized items. Before any artifact read or CLI validation, PM walks the
OpenSpec tree without following symlinks and enforces a per-project aggregate
budget of 25,000 entries and 64 MiB across recognized files. Exceeding either
budget returns `openspec.scan_budget_exceeded`, omits partial artifact data,
and does not start validation subprocesses.

Task parsing counts only CommonMark task-list items outside fenced code blocks:

```text
- [ ] pending
- [x] complete
- [X] complete
```

Other bracket values are ignored. A task file with no recognized tasks is
`no_tasks`, not zero percent or complete.

### Optional CLI validation

When a compatible OpenSpec executable is installed, PM enriches each safe
active change through the documented non-interactive JSON validation surface:

```text
openspec validate <change-id> --type change --strict --json --no-interactive
```

`<change-id>` is passed as one argument, never interpolated into a command
string.

Operational restrictions:

- never use `npx` or download a package from an HTTP request;
- never invoke a shell;
- set project working directory and null stdin;
- set `OPENSPEC_TELEMETRY=0`;
- set `DO_NOT_TRACK=1` and `OPENSPEC_CONCURRENCY=1`;
- use a two-second timeout;
- bound stdout and stderr to 2 MiB each;
- use bounded concurrency;
- sanitize non-zero exits and malformed JSON;
- do not send raw output to the browser.

Missing or incompatible CLI state serializes as `unavailable`, not a project
failure.

## Progress Semantics

PM separates four dimensions:

| Dimension | Meaning |
|---|---|
| Planning | Required artifact readiness |
| Delivery | Exact completed and total task counts |
| Quality | OpenSpec validation: valid, invalid, unavailable |
| Freshness | Latest recognized source modification time |

Delivery state is:

- `no_tasks`;
- `not_started`;
- `in_progress`;
- `tasks_complete`.

`archive_candidate` is true only when:

1. required artifacts are ready, respecting an explicit provider-declared
   artifact skip such as OpenSpec `skip_specs: true`;
2. at least one task exists;
3. all tasks are complete;
4. validation is valid.

When tasks are complete but validation is unavailable, the UI says exactly that.
It does not claim the change is ready to archive. PM does not combine unrelated
task lists into a project or portfolio completion percentage.

Task completion is not evidence that work is merged, tested, deployed, or
released.

## Implementation Architecture

### Current dashboard

The current dashboard is:

- a Hyper handler inside the PM reverse-proxy daemon;
- bound to loopback;
- served for reserved dashboard hosts before application route lookup;
- a React/Vite/shadcn UI compiled into fixed static assets;
- embedded into the Rust binary with `include_bytes!`;
- backed by `/api/dashboard` schema version 1;
- polled every five seconds while Processes is visible and idle.

It is not an Axum API or Next.js application. Projects must extend this same
deployment rather than add a server or port.

### Implemented Rust modules

```text
src/planning/
├── mod.rs
├── config.rs
├── model.rs
├── root.rs
├── scanner.rs
├── openspec.rs
└── cache.rs

src/commands/planning.rs
src/commands/proxy/dashboard_projects.rs
```

The portfolio read model is provider-neutral. It normalizes OpenSpec rather than
serializing OpenSpec-native objects directly. The new projects handler remains
a sibling of the existing `src/commands/proxy/dashboard.rs`, which keeps
process-dashboard dispatch and shared response security headers.

### Projects API

```json
{
  "schema_version": 1,
  "generated_at": "2026-07-27T15:00:00Z",
  "stale": false,
  "summary": {
    "project_count": 1,
    "configured_count": 1,
    "active_change_count": 0,
    "attention_count": 0
  },
  "projects": [
    {
      "id": "prod/korion",
      "workspace": "prod",
      "project": "korion",
      "root_state": "available",
      "product": {
        "state": "configured",
        "source": "product_descriptor",
        "name": "Korion",
        "kind": "application",
        "summary": "Visual vocabulary learning.",
        "status": "active",
        "stage": "build"
      },
      "prd": {
        "state": "present",
        "path": "docs/product/PRD.md"
      },
      "technical_profile": {
        "state": "missing",
        "services": []
      },
      "planning": {
        "state": "available",
        "provider": "openspec",
        "source": "configured",
        "capabilities": [],
        "active_changes": [],
        "archived_changes": [],
        "archived_count": 0,
        "diagnostics": []
      },
      "freshness": "2026-07-27T14:58:00Z",
      "diagnostics": []
    }
  ],
  "diagnostics": []
}
```

`freshness` and nested `source_modified_at` values are optional RFC 3339
strings. They are omitted when no recognized source timestamp is available;
they are never object values.

The endpoint is:

```text
GET  /api/projects
HEAD /api/projects
```

Mutation methods return:

```text
405 Method Not Allowed
Allow: GET, HEAD
```

The top-level and nested DTOs use explicit allowlists. Version 1 does not expose
manifest notes or tags, task text, document bodies, raw source objects, service
commands, remotes, or absolute paths. Successful GET and HEAD responses use
`Cache-Control: no-store`.

`/api/dashboard` remains the process-only schema version 1 endpoint. A process
request never triggers a planning scan.

### Diagnostic model

Diagnostics are structured and attached to the narrowest scope:

```json
{
  "code": "prd.path_escape",
  "severity": "error",
  "message": "The configured PRD resolves outside the project."
}
```

Implemented code families include:

- `project.invalid_identity`, `project.missing`, `project.not_directory`,
  `project.unreadable`;
- `link.broken`, `link.drift`, `link.invalid_target`, `link.replaced`,
  `link.unexpected`;
- `product.invalid`, `product.unsupported_version`, `product.too_large`,
  `product.not_file`, `product.path_escape`,
  `product.unreadable`;
- `prd.invalid_path`, `prd.not_file`, `prd.path_escape`, `prd.unreadable`;
- `technical.invalid`, `technical.not_file`, `technical.path_escape`,
  `technical.too_large`, `technical.unreadable`, plus scoped invalid-service
  warnings;
- scoped `openspec.*` layout, metadata, artifact, schema, and path codes such
  as `openspec.tasks_too_large`, `openspec.proposal_path_escape`, and
  `openspec.scan_budget_exceeded`;
- `openspec.cli_unavailable`, `openspec.cli_incompatible`,
  `openspec.cli_invalid`, `openspec.cli_malformed_output`,
  `openspec.cli_nonzero`, `openspec.cli_output_limit`,
  `openspec.cli_timeout`, `openspec.cli_unsafe_identifier`;
- `portfolio.refresh_failed`.

Messages returned to clients contain no absolute path, raw parser output, or
subprocess output.

## Cache and Refresh

Planning data changes much less often and is more expensive to scan than process
state.

Policy:

- portfolio TTL: 30 seconds;
- one refresh at a time;
- project-level fingerprints;
- background blocking work;
- last-known-good snapshot on refresh failure;
- Projects polling only while visible;
- manual refresh coalesced with an in-flight refresh;
- no planning scan from the five-second Processes loop.

Each cache request emits one bounded completion line to daemon stderr. A cache
miss also emits a start line. Fields are fixed-key values for request type,
cache hit/miss/shared state, fresh/stale/error outcome, duration, project and
active/archived change counts, severity counts, diagnostic-code counts, and
OpenSpec CLI failure-code counts. At most 16 diagnostic codes and eight CLI
codes are retained; each code is limited to 64 ASCII bytes and invalid codes
collapse to `diagnostic.invalid_code`. Logs never include project identifiers,
paths, diagnostic messages, source content, credentials, or raw errors.

The dashboard's Refresh action sends `Cache-Control: no-cache`. The Projects
handler treats that as an immediate revalidation request, while the cache uses
the request start time to reuse a refresh that completed while another request
was waiting. Ordinary polling continues to honor the 30-second TTL.

Fingerprints cover:

- manifest project identity and root state;
- `.pm/product.yaml`;
- `.project.yaml`;
- PRD file metadata;
- OpenSpec config;
- specs and active/archive directory membership;
- recognized change artifacts.

Recognized Markdown files are limited to 2 MiB each and task parsing to 10,000
recognized task items per file.

If the manifest cannot be refreshed and a prior snapshot exists, return it with
`stale: true`, its original generation time, and a global diagnostic. An
individual project or artifact failure never removes healthy projects.

## Dashboard User Experience

The embedded application gains:

```text
Processes | Projects
```

Processes remains the default. Version 1 uses hash navigation:

```text
#/processes
#/projects
#/projects/<workspace>/<project>
```

This avoids adding server history fallbacks and preserves the exact `/` asset
route.

The Projects overview shows:

- workspace and product/project name;
- summary;
- status and stage;
- technical profile state;
- PRD state;
- active change count;
- exact task ratios;
- planning validation;
- freshness;
- attention diagnostics.

Filters:

- workspace;
- status;
- stage;
- attention.

Project detail separates:

- Product brief;
- Stack and standards;
- Active changes;
- Current specs;
- Archived changes.

Text accompanies every status color. Required states include loading, empty,
missing configuration, invalid configuration, stale cache, and partial errors.
The dashboard contains no editor, task toggle, archive button, shell action,
project membership action, or process lifecycle action.

## Planning CLI

The following commands are implemented:

```text
pm planning init [@workspace/project] [--name <name>] [--kind <kind>]
                 [--summary <text>] [--status <status>] [--stage <stage>]
                 [--prd <path>] [--planning-root <path>] [--dry-run]
pm planning status [@workspace/project] [--all] [--json]
pm planning check [@workspace/project] [--all] [--strict] [--json]
```

### `pm planning init`

- defaults to the registered project containing the current directory;
- refuses to overwrite an existing descriptor;
- defaults name to the manifest project name, status to `active`, and stage to
  `planning`;
- prompts for missing product fields interactively;
- requires `--kind` and `--summary` without a TTY;
- points to an existing PRD rather than moving it;
- requires `--prd` non-interactively when candidates are ambiguous;
- previews created files with `--dry-run`;
- may adopt an existing recognizable safe OpenSpec root through
  `--planning-root` without rewriting it;
- creates files through root-anchored, no-follow, exclusive operations and
  cleans up its descriptor reservation if PRD creation fails;
- never invokes `openspec init` implicitly.

### `pm planning status`

Uses the same normalized model as `/api/projects` and supports human and JSON
output.

### `pm planning check`

Is read-only. It validates descriptor schema, path containment, root safety,
technical profile, provider structure, artifact limits, and available
validation.

Default mode treats missing optional adoption and unavailable OpenSpec CLI as
warnings. `--strict` makes invalid descriptors, unsafe paths, malformed
planning data, and failed available validation return non-zero.

## PM and OpenSpec Configuration

### PM `config.json`

The first portfolio release needs no new machine-local config or port. It reuses:

```json
{
  "dev": {
    "proxy_port": 7100,
    "dashboard_hosts": ["optional-exact-host.example.ts.net"]
  }
}
```

The actual configured proxy port replaces `7100`. Dashboard hosts remain exact;
wildcards are not allowed.

### `openspec/config.yaml`

The repository config should:

- identify the current PRD and stable operations guide;
- declare authority boundaries;
- require proposal scope and non-goals;
- require testable normative scenarios;
- require design coverage for trust, migration, failures, and operations;
- require tasks for tests, security, documentation, and final verification.

Long stack standards should live at stable repo-local paths and be referenced,
not copied into OpenSpec's context.

### Stable ports

No new stable port is allocated. The portfolio API and view use the existing PM
proxy. If a future implementation introduces another listener, it must follow
PM port allocation policy before starting.

## Security and Privacy

Loopback is not authentication. Other local processes may connect, and an exact
configured Tailnet hostname may forward the dashboard.

Version 1 therefore:

- returns metadata, not document bodies;
- exposes no absolute paths or link targets;
- exposes no remotes, commands, environment values, credentials, logs, or raw
  errors;
- does not add CORS;
- preserves CSP, `nosniff`, no-referrer, and frame restrictions;
- renders repository values as text, never injected HTML;
- has no arbitrary file endpoint;
- has no browser mutations;
- uses fixed, non-shell optional subprocess invocation;
- bounds file size, output, duration, task count, and concurrency;
- uses read-only loaders that do not create missing PM state;
- root-anchors recognized reads and init writes;
- rejects an over-budget OpenSpec tree before content or subprocess work.

## Build and Release Operations

The frontend build output is committed and embedded. Direct `cargo build` does
not first rebuild the dashboard; it embeds whatever is already in
`dashboard-ui/dist`.

Maintainer workflow:

```bash
make governance-verify
make dashboard-verify
cargo fmt --check
cargo test
cargo clippy -- -D warnings
```

`make governance-verify`:

1. tests the repository-local Markdown link checker;
2. checks every Git-owned Markdown relative link without network access;
3. installs the frozen root tooling dependencies;
4. asserts OpenSpec CLI version 1.6.0;
5. validates every current spec and active change strictly with telemetry off.

The root `pnpm-workspace.yaml` records `allowBuilds:
'@fission-ai/openspec': false`. Version 1.6.0 ships its runnable CLI and needs
no dependency build step; its optional completion-hint postinstall is
deliberately not executed in local or CI installs.

`make dashboard-verify` includes that governance gate, then:

1. installs frozen dashboard dependencies;
2. runs component tests;
3. runs lint;
4. rebuilds the fixed asset set;
5. compares the clean rebuild with a temporary snapshot of
   `dashboard-ui/dist` and fails on any byte or file-set difference.

The current Vite contract allows:

```text
index.html
pm-dashboard.js
pm-dashboard.css
```

Code splitting, hashed asset names, or new static files require coordinated
changes to Vite verification and the Rust embedded-asset allowlist.

The archived implementation history and the two merged current capability
specifications are linked under [Stable References](#stable-references).

The pin is repository tooling only. A separately launched `pmd` reports
runtime validation as unavailable unless its trusted `PATH` also contains a
compatible executable; it does not silently execute
`node_modules/.bin/openspec` from each managed project.

## Operations and Troubleshooting

### Normal checks

Current:

```bash
pm proxy status
pm check
pm project check --all
pm ports check --all
```

```bash
pm planning status --all
pm planning check --all
```

### Common states

| Symptom | Meaning | Action |
|---|---|---|
| Product not configured | `.pm/product.yaml` is absent | Adopt explicitly; do not create from a dashboard read |
| Descriptor invalid | YAML, enum, field, size, or version error | Correct the repository file and rerun check |
| PRD missing | Configured relative file does not exist | Restore it or update the pointer |
| Invalid path | Absolute, parent, or symlink escape | Move or repoint inside the effective root |
| Technical profile missing | No `.project.yaml`; manifest cache may exist | Run the existing technical init/adoption workflow |
| OpenSpec inferred | Descriptor is absent and a recognizable `openspec/` tree exists | Adopt explicitly by adding the descriptor and recording the root |
| Validation unavailable | OpenSpec CLI missing or incompatible | Install a pinned compatible CLI or rely on file state without a validity claim |
| Tasks complete, not archive-ready | Validation is invalid or unavailable | Validate successfully before archive |
| Portfolio stale | Refresh failed after a previous good scan | Inspect daemon diagnostics and source permissions |
| Linked project not scanned | Link is broken, drifted, replaced, or unexpected | Use `pm check`; repair through the existing explicit path workflow |

### Logging

No new metrics server is required. Version 1 returns bounded, source-scoped
public diagnostics and emits sanitized aggregate records for:

- scan start and completion;
- duration;
- projects and changes scanned;
- cache hit and miss;
- diagnostic counts by code;
- optional CLI failure codes.

The records contain no document bodies, identifiers, paths, credentials,
remotes, diagnostic messages, raw errors, or browser responses. Scans use the
active PM config directory instead of assuming `~/.config/pm`, because `pmd`
and `PM_CONFIG_DIR` select other config directories.

## Adoption and Migration

1. Inspect the project's existing PRD candidates and OpenSpec layout.
2. Add `.pm/product.yaml` with an existing safe PRD pointer.
3. Add or update `openspec/config.yaml`; do not rewrite active or archived
   artifacts merely to adopt the dashboard.
4. Keep missing adoption neutral while migration is in progress.
5. Run the implemented `pm planning check`.
6. Enable strict CI only after the intended adoption set is explicit.
7. Move documents only through a separate intentional Git change when there is
   a real benefit.

There is no manifest or `config.json` migration for portfolio version 1.

### Initial adoption set

The 2026-07-28 rollout deliberately starts with repositories whose product
authority is unambiguous:

| Project | State | PRD authority |
|---|---|---|
| `personal/pm` | Dogfood descriptor in this change | `docs/product/PRD.md` |
| `personal/x` | Descriptor added without moving documents | `docs/prd/00-OVERVIEW.md` |
| `personal/i-learn` | Deferred while its PRD and technical config are changing | Candidate: `docs/PRD.md` |
| `personal/social-manager` | Deferred while product and delivery documents are uncommitted | Candidate: `docs/product-requirements.md` |
| `personal/stock-analyzer` | Blocked on conflicting product direction | README and `docs/PRD.md` describe different products |
| `prod/korion` | Deferred while the active iOS replan and OpenSpec changes settle | Candidate: approved iOS replan, not legacy root `PRD.md` |
| `prod/topclass` | Deferred while its PRD and technical/database work are changing | Candidate: `docs/WORLD-RANKING-HUB-PRD.md` |

Deferral is neutral dashboard state, not an error. PM did not modify those five
dirty or ambiguous repositories. Each later adoption should be its own small
repository change and must preserve the selected document in place.

## Current Known Drift

The dashboard must not claim standards compliance until these are resolved in
separate changes:

- `reconcile-axum-next-stack` owns the Axum standard's older per-project
  database and Redis ports, `_local` database naming, environment repair,
  Next.js pnpm/Turbopack, Docker, lockfile, build, and assigned-port contracts;
- the bundled configuration tree has no shared `ci/`, `docker/`, or `hooks/`
  directories even though the existing CLI can record those include flags;
- the global config manifest recognizes C while the bundled tree has no
  C-specific configuration directory;
- `embed-bundled-configs` owns the released-binary config contract currently
  split between beside-executable/current-directory discovery and binary-only
  archives;
- legacy `prd.md`, `SPEC.md`, and the plugin implementation prompt remain as
  historical records and are now marked as such;
- `repair-current-spec-documentation` owns stale active paths and incomplete
  Purpose sections.

Archived OpenSpec files are historical records. Do not rewrite them merely to
match current naming; active-state scanners must exclude `changes/archive/`.

## Verification Matrix

Implementation tests must cover:

- valid and invalid descriptor schema, enum, unknown field, and size bounds;
- safe relative paths, absolute paths, `..`, and descendant symlink escape;
- healthy managed and linked projects;
- every missing and linked-project drift state;
- missing or malformed product, technical, PRD, and OpenSpec sources;
- polyglot service projection and sensitive-field exclusion;
- fenced task examples and `[ ]`/`[x]`/`[X]` parsing;
- zero-task, partial, complete, invalid-validation, and archive-candidate states;
- missing, timed-out, non-zero, malformed, and incompatible OpenSpec CLI;
- project failure isolation and deterministic ordering;
- cache fingerprinting, invalidation, single-flight, and stale fallback;
- API GET, HEAD, 405, headers, schema, and sensitive-value absence;
- dashboard parsing, filters, hash navigation, partial states, pause, visibility,
  manual refresh, keyboard, and accessibility;
- reproducible embedded dashboard assets.

Unit and contract tests use isolated `PM_CONFIG_DIR` values and temporary base
roots. The projects HTTP integration test binds `127.0.0.1:0`, lets the OS
select the test-only port, performs a real HTTP request, and proves PM and
project directory state remain unchanged. Live dashboard QA uses a
PM-assigned stable frontend port.

## Stable References

- Current PM behavior: [`README.md`](../README.md)
- Technical config workflow: [`docs/project.md`](project.md)
- Current product intent: [`docs/product/PRD.md`](product/PRD.md)
- Product-governance capability:
  [`openspec/specs/project-governance/spec.md`](../openspec/specs/project-governance/spec.md)
- Planning-dashboard capability:
  [`openspec/specs/project-planning-dashboard/spec.md`](../openspec/specs/project-planning-dashboard/spec.md)
- Archived implementation history:
  [`2026-07-28-project-planning-dashboard`](../openspec/changes/archive/2026-07-28-project-planning-dashboard/)
- OpenSpec project configuration:
  [official customization guide](https://github.com/Fission-AI/OpenSpec/blob/main/docs/customization.md)
- OpenSpec command grammar:
  [official CLI reference](https://openspec.dev/docs/reference/cli)

The merged current capability specs are the stable normative reference.
Archived changes preserve implementation decisions and completed task history;
the remaining follow-up work stays in separate active changes.
