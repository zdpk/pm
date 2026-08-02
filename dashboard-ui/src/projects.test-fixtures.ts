import {
  projectNeedsAttention,
  type PlanningSummary,
  type PrdSummary,
  type ProjectPortfolioEntry,
  type ProjectPortfolioSnapshot,
  type ProductSummary,
  type TechnicalProfileSummary,
} from '@/dashboard-projects'

export const PROJECT_FIXTURE: ProjectPortfolioEntry = {
  id: 'personal/pm',
  workspace: 'personal',
  project: 'pm',
  root_state: 'available',
  product: {
    state: 'configured',
    source: 'product_descriptor',
    name: 'PM',
    kind: 'tool',
    summary:
      'Portable project registry, local development orchestrator, and project planning portfolio.',
    status: 'active',
    stage: 'build',
    source_modified_at: '2026-07-27T14:50:00Z',
  },
  prd: {
    state: 'present',
    path: 'docs/product/PRD.md',
    source_modified_at: '2026-07-27T14:40:00Z',
  },
  technical_profile: {
    state: 'configured',
    source: 'project_yaml',
    language: 'Rust',
    framework: 'Axum',
    config_version: '1',
    services: [
      {
        id: 'dashboard',
        directory: 'dashboard-ui',
        language: 'TypeScript',
        framework: 'React / Vite',
        port_kind: 'frontend',
        primary: true,
      },
      {
        id: 'proxy',
        directory: '.',
        language: 'Rust',
        framework: 'Axum',
        port_kind: 'backend',
      },
    ],
    guide: { id: 'rust-axum', available: true },
    repo_spec: { id: 'rust-cli', version: '2' },
    source_modified_at: '2026-07-27T14:45:00Z',
  },
  planning: {
    state: 'available',
    provider: 'openspec',
    source: 'configured',
    capabilities: [
      {
        id: 'project-planning-dashboard',
        spec: 'present',
        source_modified_at: '2026-07-27T14:52:00Z',
        diagnostics: [],
      },
    ],
    active_changes: [
      {
        id: 'project-planning-dashboard',
        schema: 'spec-driven',
        readiness: {
          proposal: 'present',
          design: 'present',
          tasks: 'present',
          specs: 'present',
          ready: true,
        },
        tasks: { completed: 8, total: 12 },
        delivery: 'in_progress',
        validation: 'valid',
        archive_candidate: false,
        source_modified_at: '2026-07-27T14:54:00Z',
        diagnostics: [],
      },
    ],
    archived_changes: [
      {
        id: 'legacy-importer',
        source_modified_at: '2026-06-14T09:30:00Z',
      },
    ],
    archived_count: 1,
    source_modified_at: '2026-07-27T14:54:00Z',
    diagnostics: [],
  },
  freshness: '2026-07-27T14:54:00Z',
  diagnostics: [],
}

type ProjectOverrides = Omit<
  Partial<ProjectPortfolioEntry>,
  'product' | 'prd' | 'technical_profile' | 'planning'
> & {
  product?: Partial<ProductSummary>
  prd?: Partial<PrdSummary>
  technical_profile?: Partial<TechnicalProfileSummary>
  planning?: Partial<PlanningSummary>
}

export function makeProject(
  overrides: ProjectOverrides = {},
): ProjectPortfolioEntry {
  return {
    ...PROJECT_FIXTURE,
    ...overrides,
    product: {
      ...PROJECT_FIXTURE.product,
      ...(overrides.product ?? {}),
    },
    prd: {
      ...PROJECT_FIXTURE.prd,
      ...(overrides.prd ?? {}),
    },
    technical_profile: {
      ...PROJECT_FIXTURE.technical_profile,
      ...(overrides.technical_profile ?? {}),
    },
    planning: {
      ...PROJECT_FIXTURE.planning,
      ...(overrides.planning ?? {}),
    },
  }
}

export function projectSnapshot(
  projects: ProjectPortfolioEntry[],
  overrides: Partial<ProjectPortfolioSnapshot> = {},
): ProjectPortfolioSnapshot {
  return {
    schema_version: 1,
    generated_at: '2026-07-27T15:00:00Z',
    stale: false,
    summary: {
      project_count: projects.length,
      configured_count: projects.filter(
        (project) => project.product.state === 'configured',
      ).length,
      active_change_count: projects.reduce(
        (total, project) => total + project.planning.active_changes.length,
        0,
      ),
      attention_count: projects.filter(projectNeedsAttention).length,
    },
    projects,
    diagnostics: [],
    ...overrides,
  }
}
