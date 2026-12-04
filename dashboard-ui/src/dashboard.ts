export const DASHBOARD_SCHEMA_VERSION = 3 as const

export type ProcessKind =
  | 'frontend'
  | 'backend'
  | 'database'
  | 'redis'
  | 'infra'
  | null

export type ProcessMode = 'background' | 'foreground'

export type ProcessStatus =
  | 'queued' | 'starting' | 'stopping' | 'stopped' | 'failed'
  | 'running'
  | 'route_missing'
  | 'route_mismatch'
  | 'stale'
  | 'not_started'

/** Coarse lifecycle. `status` stays the detailed routing signal. */
export type ProcessLifecycle = 'running' | 'stopped' | 'never_started' | 'queued' | 'starting' | 'stopping' | 'failed'

/**
 * A declared service that has never run has no PID, start time, or mode. Those
 * are optional rather than defaulted so a missing value cannot be mistaken for
 * a real one.
 */
export interface DashboardApp {
  workspace: string
  project: string
  service: string
  kind: ProcessKind
  mode: ProcessMode | null
  pid: number | null
  upstream_port: number | null
  started_at: string | null
  url: string | null
  meshnet_urls: string[]
  /** Why the last start or stop failed. Present only with a failed status. */
  error: string | null
  status: ProcessStatus
  state: ProcessLifecycle
}

export interface DashboardSnapshot {
  schema_version: typeof DASHBOARD_SCHEMA_VERSION
  apps: DashboardApp[]
  background_count: number
  foreground_count: number
  attention_count: number
  /** The declaration source could not be read, so declared-only services are missing. */
  degraded: boolean
  /** `dev.dashboard_lifecycle_controls` is on, so cards may offer start and stop. */
  lifecycle_controls: boolean
}

export type LifecycleAction = 'run' | 'stop'

/** `service: null` addresses every service of the project, like `pm run <project>`. */
export interface LifecycleTarget {
  workspace: string
  project: string
  service: string | null
}

/**
 * Browsers never add this header on their own, so its presence proves the
 * request came from a script on the dashboard's origin: any other origin's
 * attempt triggers a CORS preflight the daemon does not answer.
 */
export const LIFECYCLE_REQUEST_HEADER = 'x-pm-dashboard'

export async function requestLifecycle(
  target: LifecycleTarget,
  action: LifecycleAction,
): Promise<void> {
  const response = await fetch('/api/lifecycle', {
    method: 'POST',
    headers: {
      accept: 'application/json',
      'content-type': 'application/json',
      [LIFECYCLE_REQUEST_HEADER]: 'lifecycle',
    },
    body: JSON.stringify({ ...target, action }),
  })
  if (!response.ok) {
    const reason = (await response.text()).trim()
    throw new Error(reason || `Lifecycle request failed (${response.status}).`)
  }
}

export function lifecycleTargetKey(target: LifecycleTarget): string {
  return `${target.workspace}/${target.project}/${target.service ?? '*'}`
}

/** Queued, starting or stopping: a request is in flight for this app. */
export function isProcessTransitioning(status: ProcessStatus): boolean {
  return status === 'queued' || status === 'starting' || status === 'stopping'
}

export interface FrontendPresentation {
  displayName: string
  description: string
  faviconPath: string
}

export interface NavigationTarget {
  kind: 'Meshnet' | 'Local'
  url: string
}

/**
 * Where the dashboard is being viewed from. `*.localhost` names resolve to the
 * viewer's own machine, so a local route only reaches PM's proxy when the
 * viewer sits at the machine that runs it. Anything else — a Meshnet name, a
 * LAN address — is a remote viewer, for whom that route is a link to the
 * wrong machine: their own daemon answers "No pm route for hostname".
 */
export type Viewer = 'local' | 'meshnet'

export function detectViewer(hostname: string): Viewer {
  const host = hostname.toLowerCase()
  if (
    host === 'localhost' ||
    host === '127.0.0.1' ||
    host === '[::1]' ||
    host === '::1' ||
    host.endsWith('.localhost')
  ) {
    return 'local'
  }
  return 'meshnet'
}

const PROCESS_KINDS = new Set([
  'frontend',
  'backend',
  'database',
  'redis',
  'infra',
])
const PROCESS_MODES = new Set(['background', 'foreground'])
const PROCESS_STATUSES = new Set([
  'queued', 'starting', 'stopping', 'stopped', 'failed',
  'running',
  'route_missing',
  'route_mismatch',
  'stale',
  'not_started',
])
const PROCESS_LIFECYCLES = new Set(['running', 'stopped', 'never_started', 'queued', 'starting', 'stopping', 'failed'])

const FRONTEND_PRESENTATIONS = new Map<string, Pick<FrontendPresentation, 'description'>>([
  [
    'personal/i-learn/front',
    {
      description:
        'Cloud certification roadmaps, practice, AI tutoring and readiness.',
    },
  ],
  [
    'personal/social-manager/front',
    {
      description:
        'Multi-brand publishing operations, account health and delivery queues across connected social channels.',
    },
  ],
  [
    'personal/stock-analyzer/front',
    {
      description:
        'Evidence-backed futures flow and bio-pharma research.',
    },
  ],
  [
    'prod/korion/front',
    {
      description:
        'Visual vocabulary learning across Korean, Japanese and English.',
    },
  ],
  [
    'prod/korion/studio',
    {
      description:
        'A private content studio for characters, word art, storybooks and social publishing.',
    },
  ],
  [
    'prod/topclass/front',
    {
      description:
        'Global rankings remixed into editorial cards and short-form stories.',
    },
  ],
])

const DISPLAY_NAMES = new Map([
  ['personal/social-manager/front', 'Social Manager'],
  ['prod/korion/studio', 'Korion Studio'],
  ['prod/korion/front', 'Korion Web'],
  ['prod/korion/storybook', 'Korion Storybook'],
  ['prod/korion/wireframe', 'Korion Wireframe'],
  ['prod/korion/simulator', 'Korion Simulator'],
])

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
}

function isNonNegativeInteger(value: unknown): value is number {
  return Number.isInteger(value) && Number(value) >= 0
}

function parseApp(value: unknown, index: number): DashboardApp {
  if (!isRecord(value)) {
    throw new Error(`Dashboard app ${index} is not an object.`)
  }

  const {
    workspace,
    project,
    service,
    kind,
    mode,
    pid,
    upstream_port: upstreamPort,
    started_at: startedAt,
    url,
    meshnet_urls: meshnetUrls,
    error: appError,
    status,
    state,
  } = value

  // The runtime trio is omitted, not nulled, when a service has never run.
  const modeAbsent = mode === undefined || mode === null
  const pidAbsent = pid === undefined || pid === null
  const startedAtAbsent = startedAt === undefined || startedAt === null

  if (
    typeof workspace !== 'string' ||
    typeof project !== 'string' ||
    typeof service !== 'string' ||
    (kind !== null && (typeof kind !== 'string' || !PROCESS_KINDS.has(kind))) ||
    (!modeAbsent && (typeof mode !== 'string' || !PROCESS_MODES.has(mode))) ||
    (!pidAbsent && !isNonNegativeInteger(pid)) ||
    (upstreamPort !== null && !isNonNegativeInteger(upstreamPort)) ||
    (!startedAtAbsent && typeof startedAt !== 'string') ||
    (url !== null && typeof url !== 'string') ||
    !Array.isArray(meshnetUrls) ||
    !meshnetUrls.every((item) => typeof item === 'string') ||
    (appError !== undefined && appError !== null && typeof appError !== 'string') ||
    typeof status !== 'string' ||
    !PROCESS_STATUSES.has(status) ||
    typeof state !== 'string' ||
    !PROCESS_LIFECYCLES.has(state)
  ) {
    throw new Error(`Dashboard app ${index} does not match schema version 3.`)
  }

  return {
    workspace,
    project,
    service,
    kind: kind as ProcessKind,
    mode: modeAbsent ? null : (mode as ProcessMode),
    pid: pidAbsent ? null : (pid as number),
    upstream_port: upstreamPort,
    started_at: startedAtAbsent ? null : (startedAt as string),
    url,
    meshnet_urls: meshnetUrls,
    error: typeof appError === 'string' ? appError : null,
    status: status as ProcessStatus,
    state: state as ProcessLifecycle,
  }
}

export function parseDashboardSnapshot(value: unknown): DashboardSnapshot {
  if (!isRecord(value)) {
    throw new Error('The dashboard response is not an object.')
  }

  const {
    schema_version: schemaVersion,
    apps,
    background_count: backgroundCount,
    foreground_count: foregroundCount,
    attention_count: attentionCount,
    degraded,
    lifecycle_controls: lifecycleControls,
  } = value

  if (schemaVersion !== DASHBOARD_SCHEMA_VERSION) {
    throw new Error(`Unsupported dashboard schema version: ${String(schemaVersion)}.`)
  }
  if (!Array.isArray(apps)) {
    throw new Error('The dashboard response is missing its app list.')
  }
  if (
    !isNonNegativeInteger(backgroundCount) ||
    !isNonNegativeInteger(foregroundCount) ||
    !isNonNegativeInteger(attentionCount)
  ) {
    throw new Error('The dashboard response has invalid summary counts.')
  }
  if (degraded !== undefined && typeof degraded !== 'boolean') {
    throw new Error('The dashboard response has an invalid degraded flag.')
  }
  if (lifecycleControls !== undefined && typeof lifecycleControls !== 'boolean') {
    throw new Error('The dashboard response has an invalid lifecycle_controls flag.')
  }

  return {
    schema_version: DASHBOARD_SCHEMA_VERSION,
    apps: apps.map(parseApp),
    background_count: backgroundCount,
    foreground_count: foregroundCount,
    attention_count: attentionCount,
    // Omitted when healthy.
    degraded: degraded === true,
    // Omitted when off.
    lifecycle_controls: lifecycleControls === true,
  }
}

/** Stable card / row identity. Port and PID change; this does not. */
export function appIdentity(app: DashboardApp): string {
  return `${app.workspace}/${app.project}/${app.service}`
}

export function getFrontendPresentation(app: DashboardApp): FrontendPresentation {
  const identity = appIdentity(app)
  const presentation = FRONTEND_PRESENTATIONS.get(identity)

  return {
    displayName: DISPLAY_NAMES.get(identity) ?? (app.service === 'front' || app.service === 'web' ? app.project : `${app.project} · ${app.service}`),
    description:
      presentation?.description ?? 'A frontend application managed by PM.',
    faviconPath: `/api/favicon/${[app.workspace, app.project, app.service].map(encodeURIComponent).join('/')}`,
  }
}

export function getNavigationTarget(
  app: DashboardApp,
  viewer: Viewer = 'local',
): NavigationTarget | null {
  // Nothing is listening for either of these, so neither is a link.
  if (!isProcessRunning(app.status)) {
    return null
  }

  if (viewer === 'local') {
    return app.url ? { kind: 'Local', url: app.url } : null
  }
  const meshnetUrl = app.meshnet_urls[0]
  return meshnetUrl ? { kind: 'Meshnet', url: meshnetUrl } : null
}

/** Explain availability to the viewer opening this card. */
export function getAccessNote(app: DashboardApp, viewer: Viewer): string {
  const navigation = getNavigationTarget(app, viewer)
  if (navigation) {
    return navigation.kind
  }
  if (viewer === 'meshnet' && isProcessRunning(app.status)) {
    return 'No Meshnet address · check pm proxy status on the host'
  }
  return 'Unavailable'
}

export function isProcessRunning(status: ProcessStatus): boolean {
  return status === 'running' || status === 'route_missing' || status === 'route_mismatch'
}

/**
 * "Stopped" and "Not started" are both non-running, and the design system
 * reserves hue for meaning, so they must read apart by wording rather than by
 * a second grey.
 */
export function getLifecycleLabel(state: ProcessLifecycle): string {
  if (state === 'queued') return 'Queued'
  if (state === 'starting') return 'Starting'
  if (state === 'stopping') return 'Stopping'
  if (state === 'failed') return 'Failed'
  if (state === 'running') {
    return 'Running'
  }
  return state === 'stopped' ? 'Stopped' : 'Not started'
}

export function getRouteWarning(status: ProcessStatus): string | null {
  if (status === 'failed') return 'Start or stop failed'
  if (status === 'route_missing') {
    return 'Route missing'
  }
  if (status === 'route_mismatch') {
    return 'Route mismatch'
  }
  return null
}
