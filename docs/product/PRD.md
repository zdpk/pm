# PM Product Requirements

## Product Summary

PM is a portable project registry and local development orchestrator for people
who manage several Git repositories across multiple workspaces. It keeps project
paths deterministic, restores and reconciles local checkouts, standardizes
project configuration, allocates local development resources, and provides a
read-only view of running applications.

PM now combines that operational view with a project portfolio view so product
intent, technical configuration, active development plans, and delivery signals
can be inspected consistently without moving their source data out of each
repository.

## Problem

Managing several repositories currently requires separate, partially overlapping
sources of context:

- PM knows which projects exist and where they belong.
- `.project.yaml` describes some language, framework, and service runtime data.
- product requirements and roadmaps use project-specific names and locations.
- only some repositories use OpenSpec for requirements, design, and task plans.
- the earlier process-only dashboard did not show dormant or planned work.
- stack standards can drift away from the templates and runtime behavior they
  are intended to describe.

This makes it difficult to answer basic portfolio questions reliably:

- What products and tools are actively maintained?
- Where is the current PRD for each project?
- Which technical standards and services apply?
- What changes are active, blocked, complete, or ready to archive?
- Which project metadata is missing, invalid, or stale?

## Users

The primary user is a developer or small product owner who manages multiple
local repositories and uses coding agents as part of planning and delivery.

Secondary users are trusted collaborators who can inspect a read-only dashboard
through the local machine or an explicitly configured Meshnet hostname.

## Product Principles

### Repository-local intent

PRDs, specifications, designs, and delivery plans remain in the repository they
govern and are reviewed through Git. PM indexes and projects that information;
it does not copy the full documents into a second database.

### Explicit sources of truth

Each type of state has one authority:

- PM manifest for project membership and deterministic location.
- `.project.yaml` for technical profile and local service execution.
- `.pm/product.yaml` for product identity, lifecycle, and document pointers.
- `docs/product/PRD.md` for durable product intent.
- OpenSpec specs and changes for behavioral contracts and change delivery.
- Git and CI for implementation and verification state.

### Observation before mutation

The dashboard and portfolio scanners are read-only. Bootstrap, synchronization,
archive, and repair remain explicit CLI or Git operations with established
preview and confirmation behavior.

### Facts instead of false precision

PM does not infer a single product completion percentage. It presents separate
facts for planning artifacts, task checkboxes, validation, repository activity,
and freshness.

### Partial failure is normal

One missing checkout, invalid descriptor, unavailable OpenSpec CLI, or malformed
change must not prevent healthy projects from appearing.

### Portable and provider-neutral

The portfolio model is owned by PM. OpenSpec is the first planning provider, not
the shape of PM's public API. Future providers can project into the same
normalized read model without changing the dashboard contract.

## Goals

1. List every PM-managed project whether or not any service is running.
2. Establish a small, versioned product descriptor and a canonical PRD pointer.
3. Make language, framework, service, and standards metadata inspectable.
4. Surface repo-local OpenSpec capabilities, active changes, artifact readiness,
   task counts, validation state, and archive candidates.
5. Add a Projects view beside the existing Processes view without adding a
   second dashboard server or stable port.
6. Detect missing or invalid project governance configuration through a
   read-only check workflow.
7. Keep implementation, operating, configuration, security, migration, and
   troubleshooting rules documented and versioned with the code.

## Non-Goals

- Replacing Git hosting, pull requests, CI, issue trackers, or release systems.
- Turning the first dashboard release into a Markdown editor or lifecycle
  control plane.
- Treating a task checkbox as proof that code is merged, tested, or deployed.
- Storing credentials, environment values, logs, command arguments, or full
  remote URLs in the dashboard read model.
- Requiring a central OpenSpec Store for the initial repo-local workflow.
- Automatically moving or rewriting existing PRDs during adoption.
- Automatically fixing all current stack-guide and template drift as part of
  the planning-dashboard capability delivery.

## Current Capabilities

PM already provides:

- portable manifest-backed project and workspace management;
- strict deterministic project paths and drift reconciliation;
- recovery metadata and lazy or bulk restore;
- repo-spec version tracking and project configuration templates;
- per-project application ports and shared local infrastructure;
- orchestrated services and hostname routing through a shared proxy;
- an embedded, read-only Processes and Projects dashboard;
- a versioned, provider-neutral project portfolio API with repo-local OpenSpec
  projection and optional validation enrichment;
- `pm planning init`, `status`, and `check` adoption and inspection commands.

The current behavior is documented in `README.md` and the normative capability
specifications under `openspec/specs/`.

## Project Governance Model

Each adopted project has:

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
    └── changes/
```

Existing document locations may be retained by pointing `prd` at a safe
repository-relative path. New product projects default to
`docs/product/PRD.md`.

The stable schema, lifecycle, implementation design, operations, and rollout
contract is documented in `docs/project-planning.md`. OpenSpec current specs
become the normative capability record as changes are archived; active change
directories are temporary work-tracking artifacts.

## Success Criteria

- Every manifest project appears in the Projects read model or has a
  project-scoped diagnostic explaining why it cannot.
- A configured project exposes its product identity, lifecycle, PRD status,
  technical profile, and planning-provider health without exposing secrets.
- OpenSpec task completion is displayed as exact counts, with completed active
  changes separately identified as archive candidates.
- A failure in one project does not fail the whole endpoint.
- The existing `/api/dashboard` process contract and process refresh behavior
  remain backward compatible.
- Project planning scans do not execute on the five-second process polling loop.
- Bootstrap and check operations are deterministic, previewable where they
  mutate files, and covered by schema and integration tests.
- The release process verifies Rust, dashboard, documentation links, and
  OpenSpec structure before publishing.

## Roadmap Policy

This PRD records durable product direction. Work that changes PM is planned in
active OpenSpec changes. The OpenSpec `tasks.md` files are the implementation
checklists, and archived changes are the delivery history. A second manually
maintained checklist in this PRD would duplicate that state and is therefore
intentionally omitted.
