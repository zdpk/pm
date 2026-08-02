import ArrowUpRightIcon from 'lucide-react/dist/esm/icons/arrow-up-right'
import BoxIcon from 'lucide-react/dist/esm/icons/box'
import RefreshCwIcon from 'lucide-react/dist/esm/icons/refresh-cw'

import {
  getFrontendPresentation,
  getNavigationTarget,
  getRouteWarning,
  isProcessRunning,
  type DashboardApp,
  type DashboardSnapshot,
  type NavigationTarget,
} from '@/dashboard'
import { DashboardShell } from '@/dashboard-shell'
import { useDashboard } from '@/use-dashboard'

function processKey(app: DashboardApp) {
  return `${app.workspace}/${app.project}/${app.service}/${app.pid}`
}

function ProcessBadges({ app }: { app: DashboardApp }) {
  const running = isProcessRunning(app.status)
  const routeWarning = getRouteWarning(app.status)

  return (
    <div className="pm-app__tags">
      {running ? (
        <span className="as-badge as-badge--ok">
          <span className="as-badge__dot" />
          Running
        </span>
      ) : (
        <span className="as-badge">Stopped</span>
      )}
      {routeWarning ? (
        <span className="as-badge as-badge--danger">
          <span className="as-badge__dot" />
          {routeWarning}
        </span>
      ) : null}
      <span className="as-badge">
        {app.mode === 'background' ? 'Background' : 'Foreground'}
      </span>
    </div>
  )
}

/**
 * The one place in the dashboard where content is on screen. Chroma zero exists
 * for exactly this: the product shot is the only coloured thing in the frame.
 * The media surface does not follow the theme (--as-media) because these shots
 * are drawn on white and carry transparency — themed, they vanish in dark.
 */
function FrontendVisual({
  displayName,
  imagePath,
}: {
  displayName: string
  imagePath: string | null
}) {
  return (
    <div className="pm-app__media">
      {imagePath ? (
        <img
          src={imagePath}
          alt=""
          width="1024"
          height="1024"
          decoding="async"
        />
      ) : (
        <div className="pm-app__placeholder" aria-hidden="true">
          <BoxIcon size={24} />
          <span>{displayName}</span>
        </div>
      )}
    </div>
  )
}

/** Port, PID and Started are all countable, so the whole strip is monospaced. */
function ProcessMetadata({ app }: { app: DashboardApp }) {
  return (
    <dl className="pm-facts">
      <div>
        <dt>Port</dt>
        <dd>{app.upstream_port ?? '—'}</dd>
      </div>
      <div>
        <dt>PID</dt>
        <dd>{app.pid}</dd>
      </div>
      <div>
        <dt>Started</dt>
        <dd>{app.started_at}</dd>
      </div>
    </dl>
  )
}

function navigationActionLabel(navigation: NavigationTarget | null): string {
  if (!navigation) {
    return 'Route unavailable'
  }

  let port = ''
  try {
    port = new URL(navigation.url).port
  } catch {
    // The full target remains on the card; a malformed URL simply omits its port label.
  }
  return `Open via ${navigation.kind}${port ? ` :${port}` : ''}`
}

function FrontendCardBody({ app }: { app: DashboardApp }) {
  const presentation = getFrontendPresentation(app)
  const navigation = getNavigationTarget(app)

  return (
    <>
      <FrontendVisual
        displayName={presentation.displayName}
        imagePath={presentation.imagePath}
      />
      <div className="pm-app__body">
        <div className="pm-app__head">
          <div>
            <span className="pm-app__path">
              {app.workspace} / {app.project} / {app.service}
            </span>
            <h3 className="pm-app__title">{presentation.displayName}</h3>
          </div>
          <ProcessBadges app={app} />
        </div>
        <p className="pm-app__desc">{presentation.description}</p>
        <ProcessMetadata app={app} />
        <div className="pm-app__foot">
          {navigation ? (
            <span className="pm-app__open">
              {navigationActionLabel(navigation)}
              <ArrowUpRightIcon className="pm-icon" size={13} aria-hidden="true" />
            </span>
          ) : (
            <span className="as-muted">Route unavailable</span>
          )}
        </div>
      </div>
    </>
  )
}

function FrontendCard({ app }: { app: DashboardApp }) {
  const presentation = getFrontendPresentation(app)
  const navigation = getNavigationTarget(app)

  // A card that goes nowhere is not a link. Dimming an anchor and leaving it
  // focusable would lie to the accessibility tree.
  if (!navigation) {
    return (
      <article
        className="pm-app is-unavailable"
        aria-label={`${presentation.displayName} is unavailable`}
      >
        <FrontendCardBody app={app} />
      </article>
    )
  }

  return (
    <a
      className="pm-app"
      href={navigation.url}
      aria-label={`Open ${presentation.displayName} via ${navigation.kind}`}
    >
      <FrontendCardBody app={app} />
    </a>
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

function FrontendSection({ apps }: { apps: DashboardApp[] }) {
  return (
    <section className="pm-section" aria-labelledby="frontends-title">
      <SectionHead
        id="frontends-title"
        title="Frontend applications"
        count={String(apps.length)}
      />
      {apps.length > 0 ? (
        <div className="pm-apps">
          {apps.map((app) => (
            <FrontendCard key={processKey(app)} app={app} />
          ))}
        </div>
      ) : (
        <div className="as-empty">
          <p className="as-empty__title">No frontend applications</p>
          <p className="as-empty__hint">
            PM is not currently managing a frontend service.
          </p>
        </div>
      )}
    </section>
  )
}

/**
 * Badge in a card, status dot in a table. Same meaning, different density: a
 * table row is barely 20px tall and a badge's border and padding would draw a
 * grid inside it.
 */
function SupportingStatus({ app }: { app: DashboardApp }) {
  const running = isProcessRunning(app.status)
  const routeWarning = getRouteWarning(app.status)
  return (
    <>
      <span className={`as-status${running ? ' as-status--ok' : ''}`}>
        {running ? 'Running' : 'Stopped'}
      </span>
      {routeWarning ? (
        <>
          <br />
          <span className="as-status as-status--danger">{routeWarning}</span>
        </>
      ) : null}
    </>
  )
}

function SupportingDesktopTable({ apps }: { apps: DashboardApp[] }) {
  return (
    <div className="as-table-wrap pm-desktop-only">
      <table className="as-table">
        <thead>
          <tr>
            <th>Workspace / service</th>
            <th>Status</th>
            <th>Mode</th>
            <th className="as-num">Port</th>
            <th className="as-num">PID</th>
            <th>Started</th>
          </tr>
        </thead>
        <tbody>
          {apps.map((app) => (
            <tr key={processKey(app)}>
              <td>
                {app.workspace} / {app.project} / {app.service}
              </td>
              <td>
                <SupportingStatus app={app} />
              </td>
              <td>{app.mode === 'background' ? 'Background' : 'Foreground'}</td>
              <td className="as-num">{app.upstream_port ?? '—'}</td>
              <td className="as-num">{app.pid}</td>
              <td>{app.started_at}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

function SupportingMobileList({ apps }: { apps: DashboardApp[] }) {
  return (
    <ul className="pm-list pm-mobile-only">
      {apps.map((app) => (
        <li key={processKey(app)}>
          <div className="pm-list__stack">
            <div className="pm-list__row">
              <div>
                <span className="pm-identity__name">
                  {app.project} / {app.service}
                </span>
                <span className="pm-identity__path">{app.workspace}</span>
              </div>
              <ProcessBadges app={app} />
            </div>
            <ProcessMetadata app={app} />
          </div>
        </li>
      ))}
    </ul>
  )
}

function SupportingSection({ apps }: { apps: DashboardApp[] }) {
  if (apps.length === 0) {
    return null
  }

  return (
    <section className="pm-section" aria-labelledby="supporting-title">
      <SectionHead
        id="supporting-title"
        title="Backend & other processes"
        count={String(apps.length)}
      />
      <SupportingDesktopTable apps={apps} />
      <SupportingMobileList apps={apps} />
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
              : 'No PM processes are running'}
          </p>
          <p className="as-empty__hint">
            {error
              ? 'Nothing has been started or stopped by this view.'
              : 'Start an application through PM and it will appear here automatically.'}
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
      {[0, 1, 2].map((item) => (
        <div className="pm-skeleton-card" key={item}>
          <span
            className="as-skeleton"
            style={{ width: '100%', aspectRatio: '4 / 3' }}
          />
          <span className="as-skeleton" style={{ width: 96, height: 10 }} />
          <span className="as-skeleton" style={{ width: 150, height: 18 }} />
          <span className="as-skeleton" style={{ width: '100%', height: 34 }} />
          <span className="as-skeleton" style={{ width: '100%', height: 44 }} />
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
          title="Frontend applications"
          count="—"
        />
        <DashboardSkeleton />
      </section>
    )
  }
  if (error) {
    return <DashboardEmpty error={error} onRetry={onRetry} />
  }
  if (!snapshot || snapshot.apps.length === 0) {
    return <DashboardEmpty onRetry={onRetry} />
  }

  const frontends = snapshot.apps.filter((app) => app.kind === 'frontend')
  const supporting = snapshot.apps.filter((app) => app.kind !== 'frontend')

  return (
    <>
      <FrontendSection apps={frontends} />
      <SupportingSection apps={supporting} />
    </>
  )
}

export function ProcessesView() {
  const {
    data,
    error,
    isLoading,
    isRefreshing,
    isPaused,
    refresh,
    togglePaused,
  } = useDashboard()

  return (
    <>
      <DashboardShell
        activeView="processes"
        summaryLabel="Process fleet"
        metrics={
          data
            ? [
                { label: 'background', value: data.background_count },
                { label: 'foreground', value: data.foreground_count },
                {
                  label: 'need attention',
                  value: data.attention_count,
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
        <DashboardContent
          snapshot={data}
          error={error}
          isLoading={isLoading}
          onRetry={() => void refresh()}
        />
      </main>
    </>
  )
}
