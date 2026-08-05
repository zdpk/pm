## Why

PM currently knows every managed project but its dashboard only shows processes
that are running or remain in a process registry. Product descriptions are
hard-coded in the dashboard client, project PRDs use inconsistent names and
locations, `.project.yaml` adoption is incomplete, and only some repositories
use OpenSpec. As a result, PM cannot provide a reliable portfolio view of
product intent, technical configuration, active development plans, or planning
health.

Free-form root documents have also drifted from current behavior. PM's root
`prd.md` describes the earlier `proj` configuration tool, while the active
OpenSpec specs and README more accurately describe the implemented system. A
new governance contract is needed before adding more dashboard presentation.

## What Changes

- Introduce a repository-local `.pm/product.yaml` descriptor for product
  identity, kind, lifecycle, summary, PRD path, and planning-provider selection.
- Establish `docs/product/PRD.md` as the default durable product document for new
  projects while allowing adopted repositories to retain an existing safe
  repository-relative PRD path.
- Treat PM manifest membership, `.project.yaml`, `.pm/product.yaml`, OpenSpec,
  and Git/CI as separate authorities. Version 1 projects the repository-local
  metadata and planning sources; Git/CI remains external, so the dashboard
  makes no merged, tested, deployed, or released claim.
- Add a repo-local OpenSpec planning adapter that reports capabilities, active
  changes, artifact readiness, exact task counts, validation availability,
  freshness, and archive candidates without treating those signals as one
  completion percentage.
- Add a read-only, versioned `GET /api/projects` endpoint beside the existing
  process-only `GET /api/dashboard` endpoint.
- Add a Projects view beside Processes in the existing embedded React
  dashboard; no second web server or stable port is introduced.
- Add bootstrap and read-only check workflows for adopting product metadata,
  PRD pointers, and OpenSpec without silently moving or rewriting existing
  documents.
- Cache planning scans independently of the five-second process refresh, isolate
  errors per project, constrain every file read to an allowlisted project root,
  and keep sensitive content out of the read model.
- Document the data model, implementation boundaries, operations,
  configuration, migration, troubleshooting, and verification policy.

## Capabilities

### New Capabilities

- `project-governance`: repository-local product metadata, PRD ownership,
  technical-profile separation, planning-provider configuration, adoption, and
  read-only health diagnostics.
- `project-planning-dashboard`: normalized portfolio projection, OpenSpec
  adapter, versioned read-only API, Projects UI, cache behavior, security
  boundaries, and partial-failure semantics.

### Modified Capabilities

- None. The existing `local-dev-orchestrator` process dashboard and
  `/api/dashboard` version 1 contract remain unchanged.

## Impact

- Project configuration: new `.pm/product.yaml` schema and optional
  `.project.yaml` service metadata required to represent polyglot services and
  primary presentation explicitly.
- Rust: product descriptor types and validation, manifest-safe project
  enumeration, planning-provider adapter, OpenSpec scanner, cache, diagnostics,
  and `/api/projects` response.
- Dashboard: a shell-level Processes/Projects navigation, project overview and
  detail presentation, independent data hook, and schema validation.
- CLI: proposed planning bootstrap and check surfaces integrated with existing
  project discovery and read-only diagnostic conventions.
- Documentation: current PM PRD, project planning and operations guide, OpenSpec
  project configuration, README discovery links, and historical-document
  notices.
- Tests: path containment, symlink boundaries, malformed files, absent tools,
  per-project isolation, progress semantics, API contracts, client parsing,
  accessibility, and embedded-asset verification.

## Non-Goals

- Editing PRDs or OpenSpec artifacts from the dashboard.
- Starting, stopping, archiving, or otherwise mutating projects from the
  Projects view.
- Replacing Git, CI, pull requests, or issue tracking.
- Requiring OpenSpec Stores or another central planning repository.
- Inferring owner, priority, due date, release state, deployment state, or a
  single product-completion percentage from OpenSpec checkboxes.
- Fixing every existing Axum, Next.js, config-packaging, or documentation drift
  issue as part of this change; those are recorded prerequisites or follow-up
  changes.
