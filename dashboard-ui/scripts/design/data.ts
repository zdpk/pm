/**
 * Fixture content for the design frames.
 *
 * Typed against the dashboard's real DTOs (`import type` only — no runtime
 * coupling), so a frame cannot show a field the versioned snapshot does not
 * have, or a state value the schema does not allow. Values mirror the actual
 * `~/ws` portfolio rather than lorem: a design reviewed on invented data hides
 * exactly the density problems this dashboard has — long change ids, deep
 * paths, projects carrying two active changes at once, and rows whose product
 * descriptor failed to parse.
 */
import type { DashboardApp } from "../../src/dashboard";
import type {
  ProjectDiagnostic,
  ProjectPortfolioEntry,
} from "../../src/dashboard-projects";

export interface FrontendApp {
  app: DashboardApp;
  displayName: string;
  description: string;
  /** Mirrors getNavigationTarget(): null when the process is stale. */
  open: { kind: "Meshnet" | "Local"; port: string } | null;
}

export const FRONTENDS: FrontendApp[] = [
  {
    displayName: "Korion Studio",
    description:
      "A private content studio for characters, word art, storybooks and social publishing.",
    open: { kind: "Meshnet", port: "14311" },
    app: {
      workspace: "prod",
      project: "korion",
      service: "studio",
      kind: "frontend",
      mode: "background",
      pid: 48213,
      upstream_port: 14311,
      started_at: "Aug 2, 09:14",
      url: "http://127.0.0.1:14311",
      meshnet_urls: ["http://mac.nord:14311"],
      status: "running",
      state: "running",
      error: null,
    },
  },
  {
    displayName: "Social Manager",
    description:
      "Scheduling, review and publication for the accounts Korion feeds.",
    open: { kind: "Meshnet", port: "15208" },
    app: {
      workspace: "personal",
      project: "social-manager",
      service: "front",
      kind: "frontend",
      mode: "background",
      pid: 48355,
      upstream_port: 15208,
      started_at: "Aug 2, 09:14",
      url: "http://127.0.0.1:15208",
      meshnet_urls: ["http://mac.nord:15208"],
      status: "running",
      state: "running",
      error: null,
    },
  },
  {
    displayName: "ledger",
    description: "A frontend application managed by PM.",
    open: { kind: "Local", port: "16402" },
    app: {
      workspace: "personal",
      project: "ledger",
      service: "front",
      kind: "frontend",
      mode: "foreground",
      pid: 48771,
      upstream_port: 16402,
      started_at: "Aug 2, 10:02",
      url: "http://127.0.0.1:16402",
      meshnet_urls: [],
      status: "running",
      state: "running",
      error: null,
    },
  },
  {
    displayName: "topclass",
    description:
      "Global rankings remixed into editorial cards and short-form stories.",
    open: null,
    app: {
      workspace: "prod",
      project: "topclass",
      service: "front",
      kind: "frontend",
      mode: "foreground",
      pid: 46118,
      upstream_port: null,
      started_at: "Aug 1, 22:40",
      url: null,
      meshnet_urls: [],
      status: "stale",
      state: "stopped",
      error: null,
    },
  },
];

export const SUPPORTING: DashboardApp[] = [
  {
    workspace: "personal",
    project: "pm",
    service: "proxy",
    kind: "backend",
    mode: "background",
    pid: 47901,
    upstream_port: 8080,
    started_at: "Aug 2, 09:12",
    url: "http://127.0.0.1:8080",
    meshnet_urls: [],
    status: "running",
    state: "running",
    error: null,
  },
  {
    workspace: "prod",
    project: "korion",
    service: "api",
    kind: "backend",
    mode: "background",
    pid: 48190,
    upstream_port: 14310,
    started_at: "Aug 2, 09:14",
    url: "http://127.0.0.1:14310",
    meshnet_urls: [],
    status: "running",
    state: "running",
    error: null,
  },
  {
    workspace: "shared",
    project: "intel",
    service: "api",
    kind: "backend",
    mode: "background",
    pid: 48610,
    upstream_port: 19204,
    started_at: "Aug 2, 09:48",
    url: "http://127.0.0.1:19204",
    meshnet_urls: [],
    status: "route_mismatch",
    state: "running",
    error: null,
  },
  {
    workspace: "prod",
    project: "korean-news",
    service: "collector",
    kind: "infra",
    mode: "background",
    pid: 48402,
    upstream_port: null,
    started_at: "Aug 2, 09:15",
    url: null,
    meshnet_urls: [],
    status: "route_missing",
    state: "running",
    error: null,
  },
];

/* ── portfolio ─────────────────────────────────────────────────────────────*/

const NONE: ProjectDiagnostic[] = [];

export const PROJECTS: ProjectPortfolioEntry[] = [
  {
    id: "personal/pm",
    workspace: "personal",
    project: "pm",
    root_state: "available",
    product: {
      state: "configured",
      source: "product_descriptor",
      name: "PM",
      kind: "tool",
      summary:
        "Portable project registry, local development orchestrator, and project planning portfolio.",
      status: "active",
      stage: "build",
      source_modified_at: "2026-08-02T09:12:00Z",
    },
    prd: {
      state: "present",
      path: "docs/product/PRD.md",
      source_modified_at: "2026-08-01T18:40:00Z",
    },
    technical_profile: {
      state: "configured",
      source: "project_yaml",
      language: "Rust",
      framework: "Axum",
      config_version: "1",
      services: [
        {
          id: "dashboard",
          directory: "dashboard-ui",
          language: "TypeScript",
          framework: "React / Vite",
          port_kind: "frontend",
          primary: true,
        },
        {
          id: "proxy",
          directory: ".",
          language: "Rust",
          framework: "Axum",
          port_kind: "backend",
        },
      ],
      guide: { id: "rust-axum", available: true },
      repo_spec: { id: "rust-cli", version: "2" },
      source_modified_at: "2026-08-01T18:45:00Z",
    },
    planning: {
      state: "available",
      provider: "openspec",
      source: "configured",
      capabilities: [
        {
          id: "project-planning-dashboard",
          spec: "present",
          source_modified_at: "2026-08-02T09:05:00Z",
          diagnostics: [],
        },
        {
          id: "proxy-reverse-routing",
          spec: "present",
          source_modified_at: "2026-07-30T11:20:00Z",
          diagnostics: [],
        },
      ],
      active_changes: [
        {
          id: "dashboard-aster-design-system",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "present",
            specs: "present",
            ready: true,
          },
          tasks: { completed: 3, total: 14 },
          delivery: "in_progress",
          validation: "valid",
          archive_candidate: false,
          source_modified_at: "2026-08-02T09:05:00Z",
          diagnostics: [],
        },
        {
          id: "embed-bundled-configs",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "missing",
            tasks: "present",
            specs: "present",
            ready: false,
          },
          tasks: { completed: 9, total: 9 },
          delivery: "tasks_complete",
          validation: "unavailable",
          archive_candidate: true,
          source_modified_at: "2026-07-28T12:55:00Z",
          diagnostics: [
            {
              severity: "warning",
              code: "change.design.missing",
              message:
                "design.md is absent, so readiness cannot be derived as ready.",
            },
          ],
        },
      ],
      archived_changes: [
        {
          id: "reconcile-axum-next-stack",
          source_modified_at: "2026-07-24T08:10:00Z",
        },
        {
          id: "repair-current-spec-documentation",
          source_modified_at: "2026-07-19T16:02:00Z",
        },
      ],
      archived_count: 6,
      source_modified_at: "2026-08-02T09:05:00Z",
      diagnostics: [],
    },
    freshness: "2026-08-02T09:12:00Z",
    diagnostics: NONE,
  },
  {
    id: "prod/korion",
    workspace: "prod",
    project: "korion",
    root_state: "available",
    product: {
      state: "configured",
      source: "product_descriptor",
      name: "Korion",
      kind: "application",
      summary:
        "Visual vocabulary learning across Korean, Japanese and English, with a private studio for authoring the cards.",
      status: "active",
      stage: "operate",
      source_modified_at: "2026-08-01T22:31:00Z",
    },
    prd: {
      state: "present",
      path: "PRD.md",
      source_modified_at: "2026-07-29T10:12:00Z",
    },
    technical_profile: {
      state: "configured",
      source: "project_yaml",
      config_version: "1",
      services: [
        {
          id: "studio",
          directory: "card-studio",
          language: "TypeScript",
          framework: "Next.js",
          port_kind: "frontend",
          primary: true,
        },
        {
          id: "api",
          directory: "api",
          language: "Python",
          framework: "FastAPI",
          port_kind: "backend",
        },
        { id: "ios", directory: "ios", language: "Swift", framework: "SwiftUI" },
      ],
      guide: { id: "next-app-router", available: true },
      repo_spec: { id: "next-web", version: "3" },
      source_modified_at: "2026-07-29T10:15:00Z",
    },
    planning: {
      state: "available",
      provider: "openspec",
      source: "configured",
      capabilities: [
        {
          id: "card-generation-queue",
          spec: "present",
          source_modified_at: "2026-07-31T14:02:00Z",
          diagnostics: [],
        },
      ],
      active_changes: [
        {
          id: "add-character-authoring-modes",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "present",
            specs: "present",
            ready: true,
          },
          tasks: { completed: 22, total: 26 },
          delivery: "in_progress",
          validation: "valid",
          archive_candidate: false,
          source_modified_at: "2026-08-01T22:31:00Z",
          diagnostics: [],
        },
        {
          id: "add-card-generation-queue-workbench",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "present",
            specs: "present",
            ready: true,
          },
          tasks: { completed: 30, total: 35 },
          delivery: "in_progress",
          validation: "valid",
          archive_candidate: false,
          source_modified_at: "2026-08-01T20:10:00Z",
          diagnostics: [],
        },
        {
          id: "add-character-direction-refinement-loop",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "present",
            specs: "present",
            ready: true,
          },
          tasks: { completed: 40, total: 42 },
          delivery: "in_progress",
          validation: "valid",
          archive_candidate: false,
          source_modified_at: "2026-07-31T09:02:00Z",
          diagnostics: [],
        },
        {
          id: "localize-typing-curriculum",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "present",
            specs: "present",
            ready: true,
          },
          tasks: { completed: 4, total: 10 },
          delivery: "in_progress",
          validation: "valid",
          archive_candidate: false,
          source_modified_at: "2026-07-30T18:40:00Z",
          diagnostics: [],
        },
        {
          id: "populate-vocabulary-translations",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "present",
            specs: "present",
            ready: true,
          },
          tasks: { completed: 34, total: 38 },
          delivery: "in_progress",
          validation: "valid",
          archive_candidate: false,
          source_modified_at: "2026-07-29T12:15:00Z",
          diagnostics: [],
        },
      ],
      archived_changes: [],
      archived_count: 11,
      source_modified_at: "2026-08-01T22:31:00Z",
      diagnostics: [],
    },
    freshness: "2026-08-01T22:31:00Z",
    diagnostics: NONE,
  },
  {
    id: "personal/social-manager",
    workspace: "personal",
    project: "social-manager",
    root_state: "available",
    product: {
      state: "configured",
      source: "product_descriptor",
      name: "Social Manager",
      kind: "tool",
      summary:
        "Scheduling, review and publication for the accounts Korion feeds.",
      status: "active",
      stage: "build",
      source_modified_at: "2026-07-30T19:44:00Z",
    },
    prd: { state: "missing" },
    technical_profile: {
      state: "configured",
      source: "project_yaml",
      language: "TypeScript",
      framework: "Next.js",
      config_version: "1",
      services: [
        {
          id: "front",
          directory: "web",
          language: "TypeScript",
          framework: "Next.js",
          port_kind: "frontend",
          primary: true,
        },
      ],
      guide: { id: "next-app-router", available: true },
      source_modified_at: "2026-07-30T19:40:00Z",
    },
    planning: {
      state: "available",
      provider: "openspec",
      source: "configured",
      capabilities: [],
      active_changes: [
        {
          id: "publish-scheduling",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "present",
            specs: "missing",
            ready: false,
          },
          tasks: { completed: 4, total: 18 },
          delivery: "in_progress",
          validation: "invalid",
          archive_candidate: false,
          source_modified_at: "2026-07-30T19:44:00Z",
          diagnostics: [
            {
              severity: "error",
              code: "change.spec.unreadable",
              message:
                "specs/publish/spec.md is not valid spec-driven markdown.",
            },
          ],
        },
      ],
      archived_changes: [],
      archived_count: 2,
      source_modified_at: "2026-07-30T19:44:00Z",
      diagnostics: [],
    },
    freshness: "2026-07-30T19:44:00Z",
    diagnostics: [
      {
        severity: "warning",
        code: "prd.missing",
        message: "No PRD path is configured for this project.",
      },
    ],
  },
  {
    id: "shared/aster",
    workspace: "shared",
    project: "aster",
    root_state: "available",
    product: {
      state: "configured",
      source: "product_descriptor",
      name: "aster",
      kind: "library",
      summary:
        "A monochrome CSS design system — chroma-zero neutrals, alpha hairlines instead of panels, ink as the accent.",
      status: "active",
      stage: "operate",
      source_modified_at: "2026-08-02T11:30:00Z",
    },
    prd: { state: "not_configured" },
    technical_profile: {
      state: "configured",
      source: "project_yaml",
      language: "CSS",
      config_version: "1",
      services: [],
      source_modified_at: "2026-08-02T11:30:00Z",
    },
    planning: {
      state: "not_configured",
      capabilities: [],
      active_changes: [],
      archived_changes: [],
      archived_count: 0,
      diagnostics: [],
    },
    freshness: "2026-08-02T11:30:00Z",
    diagnostics: NONE,
  },
  {
    id: "prod/topclass",
    workspace: "prod",
    project: "topclass",
    root_state: "available",
    product: {
      state: "configured",
      source: "product_descriptor",
      name: "topclass",
      kind: "application",
      summary:
        "Global rankings remixed into editorial cards and short-form stories.",
      status: "paused",
      stage: "discovery",
      source_modified_at: "2026-06-18T07:05:00Z",
    },
    prd: {
      state: "present",
      path: "docs/product/PRD.md",
      source_modified_at: "2026-06-18T07:00:00Z",
    },
    technical_profile: {
      state: "configured",
      source: "project_yaml",
      language: "TypeScript",
      framework: "Next.js",
      config_version: "1",
      services: [
        {
          id: "front",
          directory: "web",
          language: "TypeScript",
          framework: "Next.js",
          port_kind: "frontend",
          primary: true,
        },
      ],
      guide: { id: "next-app-router", available: true },
      repo_spec: { id: "next-web", version: "3" },
      source_modified_at: "2026-06-18T07:00:00Z",
    },
    planning: {
      state: "available",
      provider: "openspec",
      source: "configured",
      capabilities: [],
      active_changes: [],
      archived_changes: [],
      archived_count: 3,
      source_modified_at: "2026-06-18T07:05:00Z",
      diagnostics: [],
    },
    freshness: "2026-06-18T07:05:00Z",
    diagnostics: NONE,
  },
  {
    id: "personal/stock-analyzer",
    workspace: "personal",
    project: "stock-analyzer",
    root_state: "missing",
    product: {
      state: "invalid",
      source: "manifest_fallback",
      name: "stock-analyzer",
      source_modified_at: "2026-05-02T13:21:00Z",
    },
    prd: { state: "not_configured" },
    technical_profile: { state: "missing", services: [] },
    planning: {
      state: "not_configured",
      capabilities: [],
      active_changes: [],
      archived_changes: [],
      archived_count: 0,
      diagnostics: [],
    },
    freshness: "2026-05-02T13:21:00Z",
    diagnostics: [
      {
        severity: "error",
        code: "root.missing",
        message: "The recorded root does not resolve to a directory.",
      },
    ],
  },
  {
    id: "personal/i-learn",
    workspace: "personal",
    project: "i-learn",
    root_state: "available",
    product: {
      state: "configured",
      source: "product_descriptor",
      name: "i-learn",
      kind: "application",
      summary:
        "Spaced-repetition reading practice built on the Korion card set.",
      status: "active",
      stage: "planning",
      source_modified_at: "2026-07-22T15:40:00Z",
    },
    prd: {
      state: "present",
      path: "docs/product/PRD.md",
      source_modified_at: "2026-07-22T15:30:00Z",
    },
    technical_profile: {
      state: "configured",
      source: "project_yaml",
      language: "TypeScript",
      framework: "Next.js",
      config_version: "1",
      services: [
        {
          id: "web",
          directory: "web",
          language: "TypeScript",
          framework: "Next.js",
          port_kind: "frontend",
          primary: true,
        },
      ],
      guide: { id: "next-app-router", available: true },
      repo_spec: { id: "next-web", version: "3" },
      source_modified_at: "2026-07-22T15:30:00Z",
    },
    planning: {
      state: "available",
      provider: "openspec",
      source: "configured",
      capabilities: [],
      active_changes: [
        {
          id: "reading-session-loop",
          schema: "spec-driven",
          readiness: {
            proposal: "present",
            design: "present",
            tasks: "missing",
            specs: "present",
            ready: false,
          },
          validation: "unavailable",
          archive_candidate: false,
          source_modified_at: "2026-07-22T15:40:00Z",
          diagnostics: [],
        },
      ],
      archived_changes: [],
      archived_count: 0,
      source_modified_at: "2026-07-22T15:40:00Z",
      diagnostics: [],
    },
    freshness: "2026-07-22T15:40:00Z",
    diagnostics: NONE,
  },
];

export const PORTFOLIO_SUMMARY = {
  project_count: PROJECTS.length,
  configured_count: 6,
  active_change_count: 9,
  attention_count: 3,
};

export const PORTFOLIO_GENERATED_AT = "Aug 2, 2026, 9:15 AM";

/** Shown by the `degraded` frame: stale snapshot + failed refresh together. */
export const PORTFOLIO_DIAGNOSTICS: ProjectDiagnostic[] = [
  {
    severity: "warning",
    code: "portfolio.refresh_failed",
    message: "The latest portfolio refresh failed; showing the last good scan.",
  },
  {
    severity: "info",
    code: "portfolio.partial_scan",
    message: "1 of 7 project roots was skipped because it did not resolve.",
  },
];

export const REFRESH_ERROR = "Projects request failed (503).";

/** The `sparse` detail frame: nothing planned, nothing archived, no PRD. */
export const SPARSE_PROJECT = PROJECTS[3];

/** The detail frame's subject. */
export const DETAIL_PROJECT = PROJECTS[0];
