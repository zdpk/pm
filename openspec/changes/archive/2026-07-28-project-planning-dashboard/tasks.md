## 1. Governance and documentation baseline

- [x] 1.1 Add the current PM product PRD at `docs/product/PRD.md` with durable goals, non-goals, principles, success criteria, and roadmap policy.
- [x] 1.2 Add `.pm/product.yaml` so PM dogfoods the proposed version 1 product descriptor.
- [x] 1.3 Add `openspec/config.yaml` with PM context, source-of-truth boundaries, safety rules, and artifact expectations.
- [x] 1.4 Create the change proposal, design, and normative deltas for `project-governance` and `project-planning-dashboard`.
- [x] 1.5 Add the durable `docs/project-planning.md` implementation, configuration, operations, security, migration, and troubleshooting guide.
- [x] 1.6 Add README discovery links and mark legacy root PRD/spec/plugin prompts as historical where applicable.
- [x] 1.7 Review `docs/project.md` against current `.project.yaml`, bundled config, service, and config-repo behavior; correct or explicitly track remaining drift.

## 2. Product descriptor and technical-profile models (D2, D5, D6)

- [x] 2.1 Add strict versioned Rust types for `.pm/product.yaml`, including enums, unknown-field rejection, string bounds, and the 64 KiB input limit.
- [x] 2.2 Add safe relative-path validation for `prd` and `planning.root`, including absolute, parent-component, missing, non-file, and symlink-escape cases.
- [x] 2.3 Add effective-root resolution that reuses managed-project and linked-project semantics and refuses broken, drifted, replaced, or unexpected links.
- [x] 2.4 Add optional typed `language` and `primary` fields to `ServiceDef`; verify existing `.project.yaml` files remain backward compatible.
- [x] 2.5 Add normalized `TechnicalProfileSummary` with `.project.yaml`, labeled manifest-cache fallback, service-level stacks, guide availability, and repo-spec application metadata.
- [x] 2.6 Ensure the technical projection excludes `dev_cmd`, environment values, command arguments, absolute paths, and raw repo metadata.

## 3. Provider-neutral portfolio scanner (D1, D4, D5, D11)

- [x] 3.1 Add the `src/planning/` module boundary and normalized public read-model types.
- [x] 3.2 Enumerate every non-system manifest project exactly once with stable `<workspace>/<project>` identity and deterministic ordering.
- [x] 3.3 Preserve missing and unreadable projects as entries with scoped diagnostics; never discover or adopt untracked directories.
- [x] 3.4 Isolate descriptor, PRD, technical-profile, provider, change, and artifact errors at the narrowest scope.
- [x] 3.5 Add stable diagnostic codes, `info|warning|error` severity, bounded public messages, and sanitized local logging.
- [x] 3.6 Add fixture builders for healthy managed projects, healthy linked projects, missing roots, and every linked-project drift state.

## 4. OpenSpec filesystem and validation adapter (D7, D8)

- [x] 4.1 Implement explicit-first provider resolution: configured descriptor root, intentional not-configured state, absent-descriptor legacy inference, and no invalid-descriptor fallback.
- [x] 4.2 Enumerate current specs, active changes, archived changes, standard artifacts, delta specs, and bounded supported `.openspec.yaml` metadata including schema and `skip_specs`, without following symlink escapes.
- [x] 4.3 Parse task-list items outside fenced code blocks with `[ ]`, `[x]`, and `[X]` semantics; enforce the 2 MiB artifact and 10,000-task limits.
- [x] 4.4 Derive separate planning readiness (including provider-declared skips), delivery state and counts, validation state, freshness, and strict `archive_candidate` semantics.
- [x] 4.5 Implement optional fixed-argv `openspec` JSON enrichment with no shell, null stdin, two-second timeout, 2 MiB output bounds, telemetry disabled, and bounded concurrency.
- [x] 4.6 Treat missing CLI, incompatible version/output, timeout, and non-zero exit as provider diagnostics while preserving filesystem-derived data.
- [x] 4.7 Add fixtures for PM's archived-only OpenSpec state and Korion-like mixed active states, including tasks-complete with validation unavailable.

## 5. Incremental cache and read-only projects API (D9, D10, D11)

- [x] 5.1 Add project fingerprints for descriptor, `.project.yaml`, PRD metadata, OpenSpec directory membership, and recognized artifacts.
- [x] 5.2 Add a 30-second, single-flight portfolio cache with project-level invalidation and last-known-good stale fallback.
- [x] 5.3 Run blocking scan and optional subprocess work outside the proxy listener's asynchronous request path.
- [x] 5.4 Add versioned `GET` and `HEAD /api/projects` on existing allowed dashboard hosts with `Cache-Control: no-store`.
- [x] 5.5 Reject mutation methods with 405 and `Allow: GET, HEAD`; preserve the existing `/api/dashboard` version 1 behavior.
- [x] 5.6 Add Rust contract tests for deterministic projection, partial errors, stale fallback, response headers, and absence of manifest notes/tags, task text, commands, paths, remotes, and credentials, plus no source writes.
- [x] 5.7 Verify dashboard read paths do not invoke state loaders that create missing manifest, config, port, or repository files.

## 6. Embedded Projects user experience (D12, D15)

- [x] 6.1 Split the existing application shell into accessible Processes and Projects navigation while preserving Processes as the default.
- [x] 6.2 Add strict TypeScript schema parsing for `/api/projects` version 1 and an independent project-data hook.
- [x] 6.3 Implement hash-based project overview and detail navigation without a second server, stable port, or history-route fallback.
- [x] 6.4 Build overview filters for workspace, product status, stage, and attention with deterministic sorting.
- [x] 6.5 Build project detail sections for Product brief, Stack and standards, Active changes, Current specs, and Archived changes.
- [x] 6.6 Present planning, exact task counts, validation, freshness, missing config, stale cache, and partial errors separately using text in addition to color.
- [x] 6.7 Poll Projects only while visible and no more often than every 30 seconds; support pause, focus deferral, and coalesced manual refresh.
- [x] 6.8 Add loading, empty, missing, invalid, stale, and partial-error component tests plus keyboard and accessible-name coverage.
- [x] 6.9 Rebuild committed dashboard assets and keep Vite's fixed embedded asset contract in sync with the Rust asset table.

## 7. Planning CLI and adoption workflow (D3, D13)

- [x] 7.1 Add `pm planning init` with registered-project targeting; interactive or flag-based product fields; `--prd`, `--planning-root`, and `--dry-run`; explicit overwrite refusal; and no implicit `openspec init`.
- [x] 7.2 Detect existing safe PRD candidates, preserve them by pointer, and require an explicit choice for ambiguous non-interactive adoption.
- [x] 7.3 Add `pm planning status` in human and JSON modes over the same normalized model as the API.
- [x] 7.4 Add read-only `pm planning check` with `--all`, `--strict`, and JSON modes; keep missing optional adoption and missing CLI non-fatal by default.
- [x] 7.5 Add CLI integration tests proving dry-run and check do not change repository bytes, mtimes, Git status, or PM state.
- [x] 7.6 Document the daily PRD → OpenSpec change → tasks → validation → archive operating workflow.

## 8. Follow-up stack and configuration changes (D6, D14)

- [x] 8.1 Create a follow-up OpenSpec change that reconciles the Axum standard with shared Postgres/Redis, PM-assigned ports, database naming, and runtime environment injection.
- [x] 8.2 Include Next.js pnpm/Turbopack, bundled Dockerfile, lockfile, build, and PM port-consumption reconciliation in that follow-up change; do not implement it in this change.
- [x] 8.3 Create a separate follow-up OpenSpec change to decide and implement the released-binary contract for bundled config files: package them beside the binary or truly embed them.
- [x] 8.4 Create a documentation-cleanup follow-up change for incorrect active-spec/config paths and incomplete current capability Purpose sections without rewriting archived historical artifacts.
- [x] 8.5 Do not display a standards-compliance claim until a versioned check exists; limit version 1 to guide availability and recorded application.

## 9. Security, limits, and operations verification

- [x] 9.1 Test absolute paths, parent paths, descendant symlink escape, malformed links, markup strings, shell metacharacters, the 128 KiB OpenSpec config and 64 KiB change-metadata limits, oversized artifacts, and raw-error redaction.
- [x] 9.2 Verify exact dashboard-host matching, loopback binding, CSP, `nosniff`, no-referrer, no CORS expansion, and frame restrictions for Projects and `/api/projects`.
- [x] 9.3 Add bounded planning scan logs for duration, cache hit/miss, project/change counts, diagnostic counts, and optional CLI failure without logging source content or credentials.
- [x] 9.4 Verify scans against an isolated `PM_CONFIG_DIR`, temporary base root, and OS-selected ephemeral listeners; harden recognized reads against containment-check/open races and enforce an aggregate per-project scan budget.
- [x] 9.5 Add CI checks for Markdown relative links and OpenSpec structure once the required tools are pinned and available.

## 10. Rollout, migration, and final verification

- [x] 10.1 Adopt current projects incrementally by adding descriptors and existing PRD pointers without moving documents.
- [x] 10.2 Keep missing adoption neutral until intended projects are migrated; enable strict CI only after the adoption set is explicit.
- [x] 10.3 Run `git diff --check`, `make dashboard-verify`, `cargo fmt --check`, `cargo test`, and `cargo clippy -- -D warnings`.
- [x] 10.4 Install or pin a compatible OpenSpec CLI and run `openspec validate project-planning-dashboard --strict`; record unavailable validation honestly until then.
- [x] 10.5 Confirm `/api/dashboard` schema version 1 and process polling remain unchanged through regression tests.
- [x] 10.6 Archive the change, merge both capability deltas into current specs, and replace temporary work-tracking references with stable current-spec links.
