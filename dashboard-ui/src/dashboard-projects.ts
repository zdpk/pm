export const PROJECTS_SCHEMA_VERSION = 1 as const

export type DiagnosticSeverity = 'info' | 'warning' | 'error'
export type RootState =
  | 'available'
  | 'missing'
  | 'unreadable'
  | 'invalid_link'
export type ProductKind = 'application' | 'service' | 'library' | 'tool'
export type ProductStatus = 'active' | 'paused' | 'archived'
export type ProductStage =
  | 'discovery'
  | 'planning'
  | 'build'
  | 'operate'
  | 'sunset'
export type ProductState =
  | 'configured'
  | 'missing'
  | 'invalid'
  | 'unsupported_version'
  | 'too_large'
  | 'unavailable'
export type ProductSource = 'product_descriptor' | 'manifest_fallback'
export type PrdState =
  | 'present'
  | 'missing'
  | 'invalid_path'
  | 'not_file'
  | 'unreadable'
  | 'not_configured'
  | 'unavailable'
export type TechnicalProfileState =
  | 'configured'
  | 'manifest_cache'
  | 'missing'
  | 'invalid'
  | 'too_large'
  | 'unavailable'
export type TechnicalProfileSource = 'project_yaml' | 'manifest_cache'
export type PortKind =
  | 'frontend'
  | 'backend'
  | 'database'
  | 'redis'
  | 'infra'
export type PlanningProviderKind = 'openspec'
export type PlanningSource = 'configured' | 'inferred'
export type PlanningState =
  | 'available'
  | 'degraded'
  | 'missing'
  | 'invalid'
  | 'not_configured'
  | 'unavailable'
export type ArtifactState =
  | 'present'
  | 'missing'
  | 'skipped'
  | 'too_large'
  | 'invalid'
  | 'unreadable'
export type DeliveryState =
  | 'no_tasks'
  | 'not_started'
  | 'in_progress'
  | 'tasks_complete'
export type ValidationState = 'valid' | 'invalid' | 'unavailable'

export interface ProjectDiagnostic {
  code: string
  severity: DiagnosticSeverity
  message: string
}

export interface ProductSummary {
  state: ProductState
  source: ProductSource
  name: string
  kind?: ProductKind
  summary?: string
  status?: ProductStatus
  stage?: ProductStage
  source_modified_at?: string
}

export interface PrdSummary {
  state: PrdState
  path?: string
  source_modified_at?: string
}

export interface ServiceTechnicalSummary {
  id: string
  directory: string
  language: string
  framework?: string
  port_kind?: PortKind
  primary?: boolean
}

export interface GuideSummary {
  id: string
  available: boolean
}

export interface AppliedRepoSpecSummary {
  id: string
  version: string
}

export interface TechnicalProfileSummary {
  state: TechnicalProfileState
  source?: TechnicalProfileSource
  language?: string
  framework?: string
  config_version?: string
  services: ServiceTechnicalSummary[]
  guide?: GuideSummary
  repo_spec?: AppliedRepoSpecSummary
  source_modified_at?: string
}

export interface ArtifactReadiness {
  proposal: ArtifactState
  design: ArtifactState
  tasks: ArtifactState
  specs: ArtifactState
  ready: boolean
}

export interface TaskProgress {
  completed: number
  total: number
}

export interface CapabilitySummary {
  id: string
  spec: ArtifactState
  source_modified_at?: string
  diagnostics: ProjectDiagnostic[]
}

export interface ArchivedChangeSummary {
  id: string
  source_modified_at?: string
}

export interface ChangeSummary {
  id: string
  schema?: string
  readiness?: ArtifactReadiness
  tasks?: TaskProgress
  delivery?: DeliveryState
  validation: ValidationState
  archive_candidate?: boolean
  source_modified_at?: string
  diagnostics: ProjectDiagnostic[]
}

export interface PlanningSummary {
  state: PlanningState
  provider?: PlanningProviderKind
  source?: PlanningSource
  capabilities: CapabilitySummary[]
  active_changes: ChangeSummary[]
  archived_changes: ArchivedChangeSummary[]
  archived_count: number
  source_modified_at?: string
  diagnostics: ProjectDiagnostic[]
}

export interface ProjectPortfolioEntry {
  id: string
  workspace: string
  project: string
  root_state: RootState
  product: ProductSummary
  prd: PrdSummary
  technical_profile: TechnicalProfileSummary
  planning: PlanningSummary
  freshness?: string
  diagnostics: ProjectDiagnostic[]
}

export interface ProjectPortfolioSummary {
  project_count: number
  configured_count: number
  active_change_count: number
  attention_count: number
}

export interface ProjectPortfolioSnapshot {
  schema_version: typeof PROJECTS_SCHEMA_VERSION
  generated_at: string
  stale: boolean
  summary: ProjectPortfolioSummary
  projects: ProjectPortfolioEntry[]
  diagnostics: ProjectDiagnostic[]
}

const DIAGNOSTIC_SEVERITIES = [
  'info',
  'warning',
  'error',
] as const satisfies readonly DiagnosticSeverity[]
const ROOT_STATES = [
  'available',
  'missing',
  'unreadable',
  'invalid_link',
] as const satisfies readonly RootState[]
const PRODUCT_KINDS = [
  'application',
  'service',
  'library',
  'tool',
] as const satisfies readonly ProductKind[]
const PRODUCT_STATUSES = [
  'active',
  'paused',
  'archived',
] as const satisfies readonly ProductStatus[]
const PRODUCT_STAGES = [
  'discovery',
  'planning',
  'build',
  'operate',
  'sunset',
] as const satisfies readonly ProductStage[]
const PRODUCT_STATES = [
  'configured',
  'missing',
  'invalid',
  'unsupported_version',
  'too_large',
  'unavailable',
] as const satisfies readonly ProductState[]
const PRODUCT_SOURCES = [
  'product_descriptor',
  'manifest_fallback',
] as const satisfies readonly ProductSource[]
const PRD_STATES = [
  'present',
  'missing',
  'invalid_path',
  'not_file',
  'unreadable',
  'not_configured',
  'unavailable',
] as const satisfies readonly PrdState[]
const TECHNICAL_STATES = [
  'configured',
  'manifest_cache',
  'missing',
  'invalid',
  'too_large',
  'unavailable',
] as const satisfies readonly TechnicalProfileState[]
const TECHNICAL_SOURCES = [
  'project_yaml',
  'manifest_cache',
] as const satisfies readonly TechnicalProfileSource[]
const PORT_KINDS = [
  'frontend',
  'backend',
  'database',
  'redis',
  'infra',
] as const satisfies readonly PortKind[]
const PLANNING_STATES = [
  'available',
  'degraded',
  'missing',
  'invalid',
  'not_configured',
  'unavailable',
] as const satisfies readonly PlanningState[]
const ARTIFACT_STATES = [
  'present',
  'missing',
  'skipped',
  'too_large',
  'invalid',
  'unreadable',
] as const satisfies readonly ArtifactState[]
const DELIVERY_STATES = [
  'no_tasks',
  'not_started',
  'in_progress',
  'tasks_complete',
] as const satisfies readonly DeliveryState[]
const VALIDATION_STATES = [
  'valid',
  'invalid',
  'unavailable',
] as const satisfies readonly ValidationState[]

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function record(value: unknown, path: string): Record<string, unknown> {
  if (!isRecord(value)) {
    throw new Error(`${path} must be an object.`)
  }
  return value
}

function string(value: unknown, path: string): string {
  if (typeof value !== 'string') {
    throw new Error(`${path} must be a string.`)
  }
  return value
}

function boolean(value: unknown, path: string): boolean {
  if (typeof value !== 'boolean') {
    throw new Error(`${path} must be a boolean.`)
  }
  return value
}

function count(value: unknown, path: string): number {
  if (!Number.isInteger(value) || Number(value) < 0) {
    throw new Error(`${path} must be a non-negative integer.`)
  }
  return Number(value)
}

function oneOf<const Values extends readonly string[]>(
  value: unknown,
  values: Values,
  path: string,
): Values[number] {
  if (typeof value !== 'string' || !values.includes(value)) {
    throw new Error(`${path} has an unsupported value.`)
  }
  return value as Values[number]
}

function timestamp(value: unknown, path: string): string {
  const parsed = string(value, path)
  const isRfc3339 =
    /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$/.test(
      parsed,
    )
  if (!isRfc3339 || !Number.isFinite(Date.parse(parsed))) {
    throw new Error(`${path} must be an ISO-8601 timestamp.`)
  }
  return parsed
}

function optional<T>(
  value: unknown,
  parser: (present: unknown) => T,
): T | undefined {
  return value === undefined || value === null ? undefined : parser(value)
}

function array<T>(
  value: unknown,
  path: string,
  parser: (item: unknown, path: string) => T,
): T[] {
  if (!Array.isArray(value)) {
    throw new Error(`${path} must be an array.`)
  }
  return value.map((item, index) => parser(item, `${path}[${index}]`))
}

function parseDiagnostic(value: unknown, path: string): ProjectDiagnostic {
  const object = record(value, path)
  return {
    code: string(object.code, `${path}.code`),
    severity: oneOf(
      object.severity,
      DIAGNOSTIC_SEVERITIES,
      `${path}.severity`,
    ),
    message: string(object.message, `${path}.message`),
  }
}

function parseProduct(value: unknown, path: string): ProductSummary {
  const object = record(value, path)
  return {
    state: oneOf(object.state, PRODUCT_STATES, `${path}.state`),
    source: oneOf(object.source, PRODUCT_SOURCES, `${path}.source`),
    name: string(object.name, `${path}.name`),
    kind: optional(object.kind, (item) =>
      oneOf(item, PRODUCT_KINDS, `${path}.kind`),
    ),
    summary: optional(object.summary, (item) =>
      string(item, `${path}.summary`),
    ),
    status: optional(object.status, (item) =>
      oneOf(item, PRODUCT_STATUSES, `${path}.status`),
    ),
    stage: optional(object.stage, (item) =>
      oneOf(item, PRODUCT_STAGES, `${path}.stage`),
    ),
    source_modified_at: optional(object.source_modified_at, (item) =>
      timestamp(item, `${path}.source_modified_at`),
    ),
  }
}

function parsePrd(value: unknown, path: string): PrdSummary {
  const object = record(value, path)
  return {
    state: oneOf(object.state, PRD_STATES, `${path}.state`),
    path: optional(object.path, (item) => string(item, `${path}.path`)),
    source_modified_at: optional(object.source_modified_at, (item) =>
      timestamp(item, `${path}.source_modified_at`),
    ),
  }
}

function parseService(
  value: unknown,
  path: string,
): ServiceTechnicalSummary {
  const object = record(value, path)
  return {
    id: string(object.id, `${path}.id`),
    directory: string(object.directory, `${path}.directory`),
    language: string(object.language, `${path}.language`),
    framework: optional(object.framework, (item) =>
      string(item, `${path}.framework`),
    ),
    port_kind: optional(object.port_kind, (item) =>
      oneOf(item, PORT_KINDS, `${path}.port_kind`),
    ),
    primary: optional(object.primary, (item) =>
      boolean(item, `${path}.primary`),
    ),
  }
}

function parseTechnicalProfile(
  value: unknown,
  path: string,
): TechnicalProfileSummary {
  const object = record(value, path)
  const guide = optional(object.guide, (item): GuideSummary => {
    const guideObject = record(item, `${path}.guide`)
    return {
      id: string(guideObject.id, `${path}.guide.id`),
      available: boolean(guideObject.available, `${path}.guide.available`),
    }
  })
  const repoSpec = optional(
    object.repo_spec,
    (item): AppliedRepoSpecSummary => {
      const repoObject = record(item, `${path}.repo_spec`)
      return {
        id: string(repoObject.id, `${path}.repo_spec.id`),
        version: string(repoObject.version, `${path}.repo_spec.version`),
      }
    },
  )

  return {
    state: oneOf(object.state, TECHNICAL_STATES, `${path}.state`),
    source: optional(object.source, (item) =>
      oneOf(item, TECHNICAL_SOURCES, `${path}.source`),
    ),
    language: optional(object.language, (item) =>
      string(item, `${path}.language`),
    ),
    framework: optional(object.framework, (item) =>
      string(item, `${path}.framework`),
    ),
    config_version: optional(object.config_version, (item) =>
      string(item, `${path}.config_version`),
    ),
    services: array(object.services, `${path}.services`, parseService),
    guide,
    repo_spec: repoSpec,
    source_modified_at: optional(object.source_modified_at, (item) =>
      timestamp(item, `${path}.source_modified_at`),
    ),
  }
}

function parseReadiness(
  value: unknown,
  path: string,
): ArtifactReadiness {
  const object = record(value, path)
  return {
    proposal: oneOf(object.proposal, ARTIFACT_STATES, `${path}.proposal`),
    design: oneOf(object.design, ARTIFACT_STATES, `${path}.design`),
    tasks: oneOf(object.tasks, ARTIFACT_STATES, `${path}.tasks`),
    specs: oneOf(object.specs, ARTIFACT_STATES, `${path}.specs`),
    ready: boolean(object.ready, `${path}.ready`),
  }
}

function parseTaskProgress(value: unknown, path: string): TaskProgress {
  const object = record(value, path)
  const completed = count(object.completed, `${path}.completed`)
  const total = count(object.total, `${path}.total`)
  if (completed > total) {
    throw new Error(`${path}.completed cannot exceed ${path}.total.`)
  }
  return { completed, total }
}

function parseCapability(value: unknown, path: string): CapabilitySummary {
  const object = record(value, path)
  return {
    id: string(object.id, `${path}.id`),
    spec: oneOf(object.spec, ARTIFACT_STATES, `${path}.spec`),
    source_modified_at: optional(object.source_modified_at, (item) =>
      timestamp(item, `${path}.source_modified_at`),
    ),
    diagnostics: array(
      object.diagnostics,
      `${path}.diagnostics`,
      parseDiagnostic,
    ),
  }
}

function parseArchivedChange(
  value: unknown,
  path: string,
): ArchivedChangeSummary {
  const object = record(value, path)
  return {
    id: string(object.id, `${path}.id`),
    source_modified_at: optional(object.source_modified_at, (item) =>
      timestamp(item, `${path}.source_modified_at`),
    ),
  }
}

function parseChange(value: unknown, path: string): ChangeSummary {
  const object = record(value, path)
  return {
    id: string(object.id, `${path}.id`),
    schema: optional(object.schema, (item) => string(item, `${path}.schema`)),
    readiness: optional(object.readiness, (item) =>
      parseReadiness(item, `${path}.readiness`),
    ),
    tasks: optional(object.tasks, (item) =>
      parseTaskProgress(item, `${path}.tasks`),
    ),
    delivery: optional(object.delivery, (item) =>
      oneOf(item, DELIVERY_STATES, `${path}.delivery`),
    ),
    validation: oneOf(
      object.validation,
      VALIDATION_STATES,
      `${path}.validation`,
    ),
    archive_candidate: optional(object.archive_candidate, (item) =>
      boolean(item, `${path}.archive_candidate`),
    ),
    source_modified_at: optional(object.source_modified_at, (item) =>
      timestamp(item, `${path}.source_modified_at`),
    ),
    diagnostics: array(
      object.diagnostics,
      `${path}.diagnostics`,
      parseDiagnostic,
    ),
  }
}

function parsePlanning(value: unknown, path: string): PlanningSummary {
  const object = record(value, path)
  return {
    state: oneOf(object.state, PLANNING_STATES, `${path}.state`),
    provider: optional(object.provider, (item) =>
      oneOf(item, ['openspec'] as const, `${path}.provider`),
    ),
    source: optional(object.source, (item) =>
      oneOf(item, ['configured', 'inferred'] as const, `${path}.source`),
    ),
    capabilities: array(
      object.capabilities,
      `${path}.capabilities`,
      parseCapability,
    ),
    active_changes: array(
      object.active_changes,
      `${path}.active_changes`,
      parseChange,
    ),
    archived_changes: array(
      object.archived_changes,
      `${path}.archived_changes`,
      parseArchivedChange,
    ),
    archived_count: count(object.archived_count, `${path}.archived_count`),
    source_modified_at: optional(object.source_modified_at, (item) =>
      timestamp(item, `${path}.source_modified_at`),
    ),
    diagnostics: array(
      object.diagnostics,
      `${path}.diagnostics`,
      parseDiagnostic,
    ),
  }
}

function parseProject(
  value: unknown,
  path: string,
): ProjectPortfolioEntry {
  const object = record(value, path)
  return {
    id: string(object.id, `${path}.id`),
    workspace: string(object.workspace, `${path}.workspace`),
    project: string(object.project, `${path}.project`),
    root_state: oneOf(object.root_state, ROOT_STATES, `${path}.root_state`),
    product: parseProduct(object.product, `${path}.product`),
    prd: parsePrd(object.prd, `${path}.prd`),
    technical_profile: parseTechnicalProfile(
      object.technical_profile,
      `${path}.technical_profile`,
    ),
    planning: parsePlanning(object.planning, `${path}.planning`),
    freshness: optional(object.freshness, (item) =>
      timestamp(item, `${path}.freshness`),
    ),
    diagnostics: array(
      object.diagnostics,
      `${path}.diagnostics`,
      parseDiagnostic,
    ),
  }
}

export function compareProjects(
  left: ProjectPortfolioEntry,
  right: ProjectPortfolioEntry,
): number {
  return (
    left.workspace.localeCompare(right.workspace) ||
    left.project.localeCompare(right.project) ||
    left.id.localeCompare(right.id)
  )
}

export function parseProjectPortfolioSnapshot(
  value: unknown,
): ProjectPortfolioSnapshot {
  const object = record(value, 'Projects response')
  if (object.schema_version !== PROJECTS_SCHEMA_VERSION) {
    throw new Error(
      `Unsupported projects schema version: ${String(object.schema_version)}.`,
    )
  }

  const summaryObject = record(object.summary, 'Projects response.summary')
  return {
    schema_version: PROJECTS_SCHEMA_VERSION,
    generated_at: timestamp(
      object.generated_at,
      'Projects response.generated_at',
    ),
    stale: boolean(object.stale, 'Projects response.stale'),
    summary: {
      project_count: count(
        summaryObject.project_count,
        'Projects response.summary.project_count',
      ),
      configured_count: count(
        summaryObject.configured_count,
        'Projects response.summary.configured_count',
      ),
      active_change_count: count(
        summaryObject.active_change_count,
        'Projects response.summary.active_change_count',
      ),
      attention_count: count(
        summaryObject.attention_count,
        'Projects response.summary.attention_count',
      ),
    },
    projects: array(
      object.projects,
      'Projects response.projects',
      parseProject,
    ).sort(compareProjects),
    diagnostics: array(
      object.diagnostics,
      'Projects response.diagnostics',
      parseDiagnostic,
    ),
  }
}

export function collectProjectDiagnostics(
  project: ProjectPortfolioEntry,
): ProjectDiagnostic[] {
  return [
    ...project.diagnostics,
    ...project.planning.diagnostics,
    ...project.planning.capabilities.flatMap(
      (capability) => capability.diagnostics,
    ),
    ...project.planning.active_changes.flatMap((change) => change.diagnostics),
  ]
}

export function projectNeedsAttention(
  project: ProjectPortfolioEntry,
): boolean {
  return collectProjectDiagnostics(project).some(
    (diagnostic) => diagnostic.severity !== 'info',
  )
}
