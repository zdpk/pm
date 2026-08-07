import ArrowUpRightIcon from 'lucide-react/dist/esm/icons/arrow-up-right'
import BoxIcon from 'lucide-react/dist/esm/icons/box'
import RefreshCwIcon from 'lucide-react/dist/esm/icons/refresh-cw'

import {
  getFrontendPresentation,
  getLifecycleLabel,
  getNavigationTarget,
  getRouteWarning,
  isProcessRunning,
  type DashboardApp,
  type DashboardSnapshot,
} from '@/dashboard'
import { DashboardShell } from '@/dashboard-shell'
import { useDashboard } from '@/use-dashboard'

function processKey(app: DashboardApp) {
  // A declared service has no PID; the triple is already unique for it, and the
  // PID only disambiguates two foreground runs of the same program.
  return `${app.workspace}/${app.project}/${app.service}/${app.pid ?? 'declared'}`
}

/** Absent because the service never ran — not a value. */
const ABSENT = '—'

/** The supporting-process list keeps the full badge set; the frontend card
 * dropped it for a single status line. */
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
        // Stopped and never-started are both neutral and read apart by wording:
        // hue is reserved for meaning, and neither of these is a fault.
        <span className="as-badge">{getLifecycleLabel(app.state)}</span>
      )}
      {routeWarning ? (
        <span className="as-badge as-badge--danger">
          <span className="as-badge__dot" />
          {routeWarning}
        </span>
      ) : null}
      {app.mode ? (
        <span className="as-badge">
          {app.mode === 'background' ? 'Background' : 'Foreground'}
        </span>
      ) : null}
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
/**
 * A definition list can drop a term outright, so a service that never ran shows
 * its port and stops there. The desktop table cannot do that — a column exists
 * for every row — so it renders {@link ABSENT} instead.
 */
function ProcessMetadata({ app }: { app: DashboardApp }) {
  return (
    <dl className="pm-facts">
      <div>
        <dt>Port</dt>
        <dd>{app.upstream_port ?? ABSENT}</dd>
      </div>
      {app.pid === null ? null : (
        <div>
          <dt>PID</dt>
          <dd>{app.pid}</dd>
        </div>
      )}
      {app.started_at === null ? null : (
        <div>
          <dt>Started</dt>
          <dd>{app.started_at}</dd>
        </div>
      )}
    </dl>
  )
}

/**
 * Shot, identity, one status line — nothing else. The card used to carry a
 * description paragraph, a Port/PID/Started strip, a mode badge and a footer
 * restating the link target: six facts for a tile whose whole job is "this
 * app, is it up, go there". A PID and a start timestamp are process-table
 * facts, and the table below is where they now live alone.
 *
 * The port stays because it is how you tell two instances of the same app
 * apart, and it is the one number worth reading at a glance.
 */
function FrontendCardBody({ app }: { app: DashboardApp }) {
  const presentation = getFrontendPresentation(app)
  const navigation = getNavigationTarget(app)
  const running = isProcessRunning(app.status)
  const routeWarning = getRouteWarning(app.status)

  return (
    <>
      <FrontendVisual
        displayName={presentation.displayName}
        imagePath={presentation.imagePath}
      />
      <div className="pm-app__body">
        <div className="pm-app__head">
          <div style={{ minWidth: 0 }}>
            <span className="pm-app__path">
              {app.workspace} / {app.project} / {app.service}
            </span>
            <h3 className="pm-app__title">{presentation.displayName}</h3>
          </div>
          {/* The only affordance a launcher needs: "this leaves the dashboard".
           * A stopped card has no arrow because it has no target. */}
          {navigation ? (
            <ArrowUpRightIcon
              className="pm-app__go"
              size={15}
              aria-hidden="true"
            />
          ) : null}
        </div>
        <div className="pm-app__status">
          <span className={`as-status${running ? ' as-status--ok' : ''}`}>
            {running ? 'Running' : getLifecycleLabel(app.state)}
          </span>
          {routeWarning ? (
            <span className="as-status as-status--danger">{routeWarning}</span>
          ) : null}
          {app.upstream_port === null ? null : (
            <span className="pm-app__port">:{app.upstream_port}</span>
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
  // focusable would lie to the accessibility tree. What the old treatment did
  // get wrong is that `is-unavailable` was a 0.72 opacity and nothing else, so
  // a dead process was visually indistinguishable from a live one and the card
  // just silently ignored the click — see .pm-app.is-unavailable.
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
      // The footer that used to name the target is gone, so the tooltip carries
      // it for pointer users; aria-label already carried it for everyone else.
      title={`Open via ${navigation.kind}`}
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
        {running ? 'Running' : getLifecycleLabel(app.state)}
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
              <td>
                {app.mode
                  ? app.mode === 'background'
                    ? 'Background'
                    : 'Foreground'
                  : ABSENT}
              </td>
              <td className="as-num">{app.upstream_port ?? ABSENT}</td>
              <td className="as-num">{app.pid ?? ABSENT}</td>
              <td>{app.started_at ?? ABSENT}</td>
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
      {/* Degraded means the declaration source was unreadable, so services that
       * are not currently running are missing from the list below. Saying so is
       * the difference between a short list and a wrong one. */}
      {snapshot.degraded ? (
        <p className="as-status as-status--danger" role="status">
          Port allocations could not be read, so only running processes are
          listed.
        </p>
      ) : null}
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
