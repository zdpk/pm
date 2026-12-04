import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useId,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type FocusEvent,
  type KeyboardEvent,
  type MouseEvent,
} from 'react'
import EllipsisIcon from 'lucide-react/dist/esm/icons/ellipsis'
import LoaderCircleIcon from 'lucide-react/dist/esm/icons/loader-circle'
import RefreshCwIcon from 'lucide-react/dist/esm/icons/refresh-cw'

import {
  appIdentity,
  detectViewer,
  getAccessNote,
  getFrontendPresentation,
  getLifecycleLabel,
  getNavigationTarget,
  getRouteWarning,
  isProcessRunning,
  isProcessTransitioning,
  lifecycleTargetKey,
  requestLifecycle,
  type DashboardApp,
  type DashboardSnapshot,
  type FrontendPresentation,
  type LifecycleAction,
  type LifecycleTarget,
  type Viewer,
} from '@/dashboard'
import { DashboardShell } from '@/dashboard-shell'
import { useDashboard } from '@/use-dashboard'

/**
 * Who is looking decides what a card links to. Defaulting to `local` keeps
 * every card clickable when the page is opened on the machine itself.
 */
const ViewerContext = createContext<Viewer>('local')

/**
 * Present only when the daemon reports `lifecycle_controls`; a card with no
 * context renders no menu, so a read-only dashboard looks exactly as before.
 */
interface LifecycleControls {
  request: (target: LifecycleTarget, action: LifecycleAction) => void
  isPending: (target: LifecycleTarget) => boolean
}
const LifecycleContext = createContext<LifecycleControls | null>(null)

function processKey(app: DashboardApp) {
  // Workspace / project / service is the identity. PID and port are runtime
  // facts: including them remounts the card as a new app every time a service
  // restarts or its allocation moves.
  return app.mode === 'foreground'
    ? `${appIdentity(app)}/${app.pid}`
    : appIdentity(app)
}

function compareRunningFirst(left: DashboardApp, right: DashboardApp) {
  return (
    Number(isProcessRunning(right.status)) -
    Number(isProcessRunning(left.status))
  )
}

function getFrontendStatus(app: DashboardApp) {
  const running = isProcessRunning(app.status)
  const routeWarning = getRouteWarning(app.status)
  const lifecycle = getLifecycleLabel(app.state)

  return {
    summary: routeWarning ? 'Needs attention' : lifecycle,
    detail: routeWarning ? `${lifecycle} · ${routeWarning}` : lifecycle,
    tone: routeWarning ? 'attention' : running ? 'running' : 'idle',
  } as const
}

/** Real site icons stay legible at their natural scale, including stopped apps. */
function FrontendVisual({
  displayName,
  faviconPath,
}: {
  displayName: string
  faviconPath: string
}) {
  const [failedPath, setFailedPath] = useState<string | null>(null)
  const initials = displayName.split(/[\s·_-]+/).filter(Boolean)
    .map((part) => [...part][0]).slice(0, 2).join('').toUpperCase()

  return (
    <div className="as-tile__media pm-app__media">
      {failedPath !== faviconPath ? (
        <img
          src={faviconPath}
          alt=""
          width="40"
          height="40"
          decoding="async"
          onError={() => setFailedPath(faviconPath)}
        />
      ) : (
        <div className="pm-app__placeholder" aria-hidden="true">
          <span>{initials}</span>
        </div>
      )}
    </div>
  )
}

function FrontendCardBody({
  presentation,
  status,
}: {
  presentation: FrontendPresentation
  status: ReturnType<typeof getFrontendStatus>
}) {
  return (
    <>
      <FrontendVisual
        displayName={presentation.displayName}
        faviconPath={presentation.faviconPath}
      />
      <div className="pm-app__body">
        <span
          className={`pm-app__status-dot is-${status.tone}`}
          aria-hidden="true"
        />
        <div className="pm-app__label">
          <h4 className="as-tile__title pm-app__title">
            {presentation.displayName}
          </h4>
          <span className="as-tile__meta pm-app__summary">
            {status.summary}
          </span>
        </div>
      </div>
    </>
  )
}

function FrontendTooltip({
  app,
  id,
  presentation,
  status,
  style,
}: {
  app: DashboardApp
  id: string
  presentation: FrontendPresentation
  status: ReturnType<typeof getFrontendStatus>
  style: CSSProperties
}) {
  const viewer = useContext(ViewerContext)
  return (
    <div
      className="as-tooltip pm-app__tooltip"
      id={id}
      role="tooltip"
      style={style}
    >
      <span className="pm-app__tooltip-path">{appIdentity(app)}</span>
      <p className="pm-app__tooltip-description">{presentation.description}</p>
      <dl className="pm-app__tooltip-meta">
        <div>
          <dt>Status</dt>
          <dd>{status.detail}</dd>
        </div>
        <div>
          <dt>Access</dt>
          <dd>{getAccessNote(app, viewer)}</dd>
        </div>
        {app.error ? (
          <div>
            <dt>Error</dt>
            <dd>{app.error}</dd>
          </div>
        ) : null}
      </dl>
    </div>
  )
}

function FrontendCard({ app }: { app: DashboardApp }) {
  const presentation = getFrontendPresentation(app)
  const viewer = useContext(ViewerContext)
  const navigation = getNavigationTarget(app, viewer)
  const status = getFrontendStatus(app)
  const tooltipId = useId()
  const [tooltipStyle, setTooltipStyle] = useState<CSSProperties | null>(null)

  const showDetails = (target: HTMLElement) => {
    const rect = target.getBoundingClientRect()
    const edge = 16
    const gap = 8
    const estimatedHeight = 160
    const width = Math.min(260, window.innerWidth - edge * 2)
    const centeredLeft = Math.max(
      edge,
      Math.min(
        rect.left + rect.width / 2 - width / 2,
        window.innerWidth - width - edge,
      ),
    )
    const alignedTop = Math.max(
      edge,
      Math.min(rect.top, window.innerHeight - estimatedHeight - edge),
    )
    const fitsRight = rect.right + gap + width <= window.innerWidth - edge
    const fitsLeft = rect.left - gap - width >= edge

    if (fitsRight || fitsLeft) {
      setTooltipStyle({
        left: fitsRight ? rect.right + gap : rect.left - width - gap,
        top: alignedTop,
        width,
      })
      return
    }

    const roomBelow = window.innerHeight - rect.bottom - edge
    const roomAbove = rect.top - edge

    setTooltipStyle({
      bottom:
        roomBelow < estimatedHeight && roomAbove > roomBelow
          ? window.innerHeight - rect.top + gap
          : undefined,
      left: centeredLeft,
      top:
        roomBelow >= estimatedHeight || roomBelow >= roomAbove
          ? rect.bottom + gap
          : undefined,
      width,
    })
  }

  const sharedProps = {
    'aria-describedby': tooltipStyle ? tooltipId : undefined,
    onBlur: (event: FocusEvent<HTMLElement>) => {
      if (!event.currentTarget.matches(':hover')) {
        setTooltipStyle(null)
      }
    },
    onFocus: (event: FocusEvent<HTMLElement>) =>
      showDetails(event.currentTarget),
    onKeyDown: (event: KeyboardEvent<HTMLElement>) => {
      if (event.key === 'Escape') {
        setTooltipStyle(null)
      }
    },
    onMouseEnter: (event: MouseEvent<HTMLElement>) =>
      showDetails(event.currentTarget),
    onMouseLeave: (event: MouseEvent<HTMLElement>) => {
      if (document.activeElement !== event.currentTarget) {
        setTooltipStyle(null)
      }
    },
  }

  const content = (
    <>
      <FrontendCardBody presentation={presentation} status={status} />
      {tooltipStyle ? (
        <FrontendTooltip
          app={app}
          id={tooltipId}
          presentation={presentation}
          status={status}
          style={tooltipStyle}
        />
      ) : null}
    </>
  )

  const card = navigation ? (
    <a
      className="as-tile pm-app"
      href={navigation.url}
      aria-label={`Open ${presentation.displayName} via ${navigation.kind}`}
      {...sharedProps}
    >
      {content}
    </a>
  ) : (
    <article
      className="as-tile pm-app is-unavailable"
      aria-label={`${presentation.displayName} is unavailable`}
      tabIndex={0}
      {...sharedProps}
    >
      {content}
    </article>
  )

  // The menu sits beside the card, not inside it: a button inside a link is
  // two interactive elements in one, which no browser or screen reader
  // handles the same way.
  return (
    <div className="pm-app-shell">
      {card}
      <LifecycleMenu app={app} displayName={presentation.displayName} />
    </div>
  )
}

function LifecycleMenu({
  app,
  displayName,
}: {
  app: DashboardApp
  displayName: string
}) {
  const lifecycle = useContext(LifecycleContext)
  const [open, setOpen] = useState(false)
  const menuId = useId()
  const rootRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open) {
      return
    }
    const closeOnOutsideClick = (event: globalThis.MouseEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false)
      }
    }
    document.addEventListener('mousedown', closeOnOutsideClick)
    return () => document.removeEventListener('mousedown', closeOnOutsideClick)
  }, [open])

  if (!lifecycle) {
    return null
  }

  const service: LifecycleTarget = {
    workspace: app.workspace,
    project: app.project,
    service: app.service,
  }
  const project: LifecycleTarget = { ...service, service: null }
  const running = isProcessRunning(app.status)
  const busy =
    isProcessTransitioning(app.status) ||
    lifecycle.isPending(service) ||
    lifecycle.isPending(project)

  const act = (target: LifecycleTarget, action: LifecycleAction) => {
    setOpen(false)
    // Polling defers while a control has focus; a click that expects the
    // card to change must not keep the page from noticing that it did.
    ;(document.activeElement as HTMLElement | null)?.blur()
    lifecycle.request(target, action)
  }

  return (
    <div
      className="pm-app__actions"
      ref={rootRef}
      onKeyDown={(event: KeyboardEvent<HTMLDivElement>) => {
        if (event.key === 'Escape') {
          setOpen(false)
        }
      }}
    >
      <button
        type="button"
        className="pm-app__actions-btn"
        aria-label={`Actions for ${displayName}`}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        onClick={() => setOpen((current) => !current)}
      >
        {busy ? (
          <LoaderCircleIcon className="is-spinning" aria-hidden="true" />
        ) : (
          <EllipsisIcon aria-hidden="true" />
        )}
      </button>
      {open ? (
        <div className="pm-app__menu" role="menu" id={menuId}>
          {running ? (
            <button type="button" role="menuitem" disabled={busy} onClick={() => act(service, 'stop')}>
              Stop {app.service}
            </button>
          ) : (
            <button type="button" role="menuitem" disabled={busy} onClick={() => act(service, 'run')}>
              Run {app.service}
            </button>
          )}
          <button type="button" role="menuitem" disabled={busy} onClick={() => act(project, 'run')}>
            Run all of {app.project}
          </button>
          <button type="button" role="menuitem" disabled={busy} onClick={() => act(project, 'stop')}>
            Stop all of {app.project}
          </button>
        </div>
      ) : null}
    </div>
  )
}

function SectionHead({
  id,
  title,
  count,
}: {
  id: string
  title: string
  count: string
}) {
  return (
    <div className="as-section-head">
      <h2 className="as-section-head__title" id={id}>
        {title}
      </h2>
      <span className="as-section-head__count">{count}</span>
    </div>
  )
}

function WorkspaceApps({ workspace, apps }: { workspace: string; apps: DashboardApp[] }) {
  const titleId = useId()
  return (
    <section className="pm-workspace" aria-labelledby={titleId}>
      <div className="pm-workspace__head">
        <h3 id={titleId}>{workspace}</h3>
        <span className="pm-workspace__count">{apps.length} {apps.length === 1 ? 'app' : 'apps'}</span>
      </div>
      <div className="pm-apps">
        {[...apps].sort(compareRunningFirst).map((app) => (
          <FrontendCard key={processKey(app)} app={app} />
        ))}
      </div>
    </section>
  )
}

function FrontendSection({ apps }: { apps: DashboardApp[] }) {
  const workspaces = new Map<string, DashboardApp[]>()
  for (const app of apps) {
    const group = workspaces.get(app.workspace) ?? []
    group.push(app)
    workspaces.set(app.workspace, group)
  }
  return (
    <section className="pm-section" aria-labelledby="frontends-title">
      <SectionHead
        id="frontends-title"
        title="Applications"
        count={String(apps.length)}
      />
      {apps.length > 0 ? (
        <div className="pm-workspaces">
          {[...workspaces].sort(([left], [right]) => left.localeCompare(right)).map(([workspace, group]) => (
            <WorkspaceApps key={workspace} workspace={workspace} apps={group} />
          ))}
        </div>
      ) : (
        <div className="as-empty">
          <p className="as-empty__title">No applications</p>
          <p className="as-empty__hint">
            PM is not currently managing a frontend application.
          </p>
        </div>
      )}
    </section>
  )
}

function DashboardEmpty({
  error,
  onRetry,
}: {
  error?: string
  onRetry: () => void
}) {
  return (
    <>
      {error ? (
        <div className="as-alert as-alert--danger" role="status">
          <div>
            <span className="as-alert__title">Dashboard unavailable</span> —{' '}
            <span>{error}</span>
          </div>
        </div>
      ) : null}
      <div className="pm-empty-wrap">
        <div className="as-empty">
          <p className="as-empty__title">
            {error
              ? 'PM could not read the process snapshot.'
              : 'No applications'}
          </p>
          <p className="as-empty__hint">
            {error
              ? 'Nothing has been started or stopped by this view.'
              : 'PM is not currently managing a frontend application.'}
          </p>
          {error ? (
            <button
              type="button"
              className="as-btn as-btn--secondary as-btn--sm"
              onClick={onRetry}
            >
              <RefreshCwIcon aria-hidden="true" />
              Try again
            </button>
          ) : null}
        </div>
      </div>
    </>
  )
}

function DashboardSkeleton() {
  return (
    <div className="pm-apps" aria-label="Dashboard loading" aria-busy="true">
      {[0, 1, 2, 3, 4, 5].map((item) => (
        <div className="as-tile pm-app pm-app--skeleton" key={item}>
          <span className="as-skeleton pm-app__skeleton-media" />
          <span className="as-skeleton" style={{ width: '72%', height: 12 }} />
          <span className="as-skeleton" style={{ width: '48%', height: 9 }} />
        </div>
      ))}
    </div>
  )
}

function DashboardContent({
  snapshot,
  error,
  isLoading,
  onRetry,
}: {
  snapshot: DashboardSnapshot | null
  error: string | null
  isLoading: boolean
  onRetry: () => void
}) {
  if (isLoading) {
    return (
      <section className="pm-section" aria-labelledby="frontends-title">
        <SectionHead
          id="frontends-title"
          title="Applications"
          count="—"
        />
        <DashboardSkeleton />
      </section>
    )
  }
  if (error) {
    return <DashboardEmpty error={error} onRetry={onRetry} />
  }
  if (!snapshot) {
    return <DashboardEmpty onRetry={onRetry} />
  }

  const frontends = snapshot.apps.filter((app) => app.kind === 'frontend')

  return (
    <>
      {/* Degraded means the declaration source was unreadable, so services that
       * are not currently running are missing from the list below. Saying so is
       * the difference between a short list and a wrong one. */}
      {snapshot.degraded ? (
        <p className="as-status as-status--danger" role="status">
          Application inventory is incomplete, so only currently running
          applications are listed.
        </p>
      ) : null}
      <FrontendSection apps={frontends} />
    </>
  )
}

export function ProcessesView({
  viewer = detectViewer(window.location.hostname),
}: {
  viewer?: Viewer
}) {
  const {
    data,
    error,
    isLoading,
    isRefreshing,
    isPaused,
    refresh,
    togglePaused,
  } = useDashboard()

  const frontendApps = data?.apps.filter((app) => app.kind === 'frontend')

  const [pending, setPending] = useState<ReadonlySet<string>>(() => new Set())
  const [actionError, setActionError] = useState<string | null>(null)
  const request = useCallback(
    async (target: LifecycleTarget, action: LifecycleAction) => {
      const key = lifecycleTargetKey(target)
      setActionError(null)
      setPending((current) => new Set(current).add(key))
      try {
        await requestLifecycle(target, action)
        // The daemon answers 202 before the work is done. The snapshot shows
        // the transition at once and the outcome a moment later.
        await refresh()
        window.setTimeout(() => void refresh(), 1_500)
      } catch (error) {
        setActionError(
          error instanceof Error ? error.message : 'The request was not accepted.',
        )
      } finally {
        setPending((current) => {
          const next = new Set(current)
          next.delete(key)
          return next
        })
      }
    },
    [refresh],
  )
  const lifecycle = useMemo<LifecycleControls | null>(
    () =>
      data?.lifecycle_controls
        ? {
            request: (target, action) => void request(target, action),
            isPending: (target) => pending.has(lifecycleTargetKey(target)),
          }
        : null,
    [data?.lifecycle_controls, pending, request],
  )

  return (
    <ViewerContext.Provider value={viewer}>
      <LifecycleContext.Provider value={lifecycle}>
      <DashboardShell
        activeView="processes"
        summaryLabel="Applications"
        metrics={
          frontendApps
            ? [
                { label: 'apps', value: frontendApps.length },
                {
                  label: 'available',
                  value: frontendApps.filter(
                    (app) => getNavigationTarget(app, viewer) !== null,
                  ).length,
                },
                {
                  label: 'need attention',
                  value: frontendApps.filter(
                    (app) =>
                      app.status !== 'running' &&
                      app.status !== 'not_started',
                  ).length,
                  attention: true,
                },
              ]
            : null
        }
        isPaused={isPaused}
        isRefreshing={isRefreshing}
        onTogglePaused={togglePaused}
        onRefresh={() => void refresh()}
      />
      <main className="pm-main">
        <h1 id="page-title" className="as-sr-only" tabIndex={-1}>
          Processes
        </h1>
        {actionError ? (
          <p className="as-status as-status--danger pm-lifecycle-error" role="alert">
            {actionError}
          </p>
        ) : null}
        <DashboardContent
          snapshot={data}
          error={error}
          isLoading={isLoading}
          onRetry={() => void refresh()}
        />
      </main>
      </LifecycleContext.Provider>
    </ViewerContext.Provider>
  )
}
