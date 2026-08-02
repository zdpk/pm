import type { ProductStage, ProductStatus } from '@/dashboard-projects'

export type ProjectStatusFilter =
  | 'all'
  | ProductStatus
  | 'not_configured'
export type ProjectStageFilter = 'all' | ProductStage | 'not_configured'
export type ProjectAttentionFilter = 'all' | 'yes' | 'no'

export interface ProjectFilters {
  workspace: string
  status: ProjectStatusFilter
  stage: ProjectStageFilter
  attention: ProjectAttentionFilter
  query: string
}

export type DashboardRoute =
  | { kind: 'processes'; key: string }
  | { kind: 'projects'; key: string; filters: ProjectFilters }
  | {
      kind: 'project'
      key: string
      workspace: string
      project: string
    }
  | { kind: 'not_found'; key: string; requested: string }

export const DEFAULT_PROJECT_FILTERS: ProjectFilters = {
  workspace: 'all',
  status: 'all',
  stage: 'all',
  attention: 'all',
  query: '',
}

const PRODUCT_STATUSES = new Set<ProjectStatusFilter>([
  'all',
  'active',
  'paused',
  'archived',
  'not_configured',
])
const PRODUCT_STAGES = new Set<ProjectStageFilter>([
  'all',
  'discovery',
  'planning',
  'build',
  'operate',
  'sunset',
  'not_configured',
])
const ATTENTION_FILTERS = new Set<ProjectAttentionFilter>(['all', 'yes', 'no'])

function safelyDecode(segment: string): string | null {
  try {
    const decoded = decodeURIComponent(segment)
    return decoded.length > 0 ? decoded : null
  } catch {
    return null
  }
}

function parseFilters(search: string): ProjectFilters {
  const params = new URLSearchParams(search)
  const status = params.get('status') ?? 'all'
  const stage = params.get('stage') ?? 'all'
  const attention = params.get('attention') ?? 'all'

  return {
    workspace: (params.get('workspace') ?? 'all').slice(0, 120),
    status: PRODUCT_STATUSES.has(status as ProjectStatusFilter)
      ? (status as ProjectStatusFilter)
      : 'all',
    stage: PRODUCT_STAGES.has(stage as ProjectStageFilter)
      ? (stage as ProjectStageFilter)
      : 'all',
    attention: ATTENTION_FILTERS.has(attention as ProjectAttentionFilter)
      ? (attention as ProjectAttentionFilter)
      : 'all',
    query: (params.get('q') ?? '').slice(0, 120),
  }
}

export function parseDashboardRoute(hash: string): DashboardRoute {
  const requested = hash || '#/processes'
  const raw = hash.replace(/^#/, '')
  const [pathname = '', search = ''] = raw.split('?', 2)
  const normalizedPath = pathname.replace(/\/+$/, '') || '/'

  if (normalizedPath === '/' || normalizedPath === '/processes') {
    return { kind: 'processes', key: 'processes' }
  }

  if (normalizedPath === '/projects') {
    const filters = parseFilters(search)
    return {
      kind: 'projects',
      key: 'projects',
      filters,
    }
  }

  const segments = normalizedPath.split('/').filter(Boolean)
  if (segments.length === 3 && segments[0] === 'projects') {
    const workspace = safelyDecode(segments[1])
    const project = safelyDecode(segments[2])
    if (workspace && project) {
      return {
        kind: 'project',
        key: `project:${workspace}/${project}`,
        workspace,
        project,
      }
    }
  }

  return { kind: 'not_found', key: `not-found:${requested}`, requested }
}

export function buildProjectOverviewHash(filters: ProjectFilters): string {
  const params = new URLSearchParams()
  if (filters.workspace !== 'all') {
    params.set('workspace', filters.workspace)
  }
  if (filters.status !== 'all') {
    params.set('status', filters.status)
  }
  if (filters.stage !== 'all') {
    params.set('stage', filters.stage)
  }
  if (filters.attention !== 'all') {
    params.set('attention', filters.attention)
  }
  if (filters.query.trim()) {
    params.set('q', filters.query)
  }
  const search = params.toString()
  return `#/projects${search ? `?${search}` : ''}`
}

export function buildProjectDetailHash(
  workspace: string,
  project: string,
): string {
  return `#/projects/${encodeURIComponent(workspace)}/${encodeURIComponent(project)}`
}

export function routeDocumentTitle(route: DashboardRoute): string {
  if (route.kind === 'project') {
    return `${route.project} · PM Projects`
  }
  if (route.kind === 'projects') {
    return 'PM Projects'
  }
  if (route.kind === 'not_found') {
    return 'Not found · PM'
  }
  return 'PM Processes'
}
