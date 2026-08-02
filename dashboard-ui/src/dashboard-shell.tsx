import PauseIcon from 'lucide-react/dist/esm/icons/pause'
import PlayIcon from 'lucide-react/dist/esm/icons/play'
import RefreshCwIcon from 'lucide-react/dist/esm/icons/refresh-cw'

import { ThemeToggle } from '@/theme'

export interface ShellMetric {
  label: string
  value: number
  /** Allowed to take danger ink, and only when non-zero. */
  attention?: boolean
}

interface DashboardShellProps {
  activeView: 'processes' | 'projects'
  summaryLabel: string
  metrics: ShellMetric[] | null
  isPaused: boolean
  isRefreshing: boolean
  onTogglePaused: () => void
  onRefresh: () => void
}

function NavigationLink({
  active,
  href,
  children,
}: {
  active: boolean
  href: string
  children: React.ReactNode
}) {
  return (
    <a
      className="pm-nav__link"
      href={href}
      aria-current={active ? 'page' : undefined}
    >
      {children}
    </a>
  )
}

function ShellSummary({
  label,
  metrics,
}: {
  label: string
  metrics: ShellMetric[] | null
}) {
  return (
    <div className="pm-rail" aria-label={`${label} summary`}>
      <span className="pm-rail__label">{label}</span>
      {metrics ? (
        metrics.map((metric) => (
          <span
            className={`pm-metric${
              metric.attention && metric.value > 0 ? ' is-attention' : ''
            }`}
            key={metric.label}
          >
            <span className="pm-metric__value">{metric.value}</span>
            {metric.label}
          </span>
        ))
      ) : (
        // Three placeholders, so the shell is the same height before and after
        // the first poll lands.
        <>
          <span className="as-skeleton" style={{ width: 74, height: 12 }} />
          <span className="as-skeleton" style={{ width: 88, height: 12 }} />
          <span className="as-skeleton" style={{ width: 104, height: 12 }} />
        </>
      )}
    </div>
  )
}

export function DashboardShell({
  activeView,
  summaryLabel,
  metrics,
  isPaused,
  isRefreshing,
  onTogglePaused,
  onRefresh,
}: DashboardShellProps) {
  return (
    <header className="pm-shell">
      <div className="pm-shell__inner">
        <div className="pm-shell__brand">
          <a className="pm-wordmark" href="#/processes" aria-label="PM dashboard home">
            PM
          </a>
          <nav className="pm-nav" aria-label="Dashboard views">
            <NavigationLink active={activeView === 'processes'} href="#/processes">
              Processes
            </NavigationLink>
            <NavigationLink active={activeView === 'projects'} href="#/projects">
              Projects
            </NavigationLink>
          </nav>
        </div>

        <ShellSummary label={summaryLabel} metrics={metrics} />

        <div className="pm-shell__theme">
          <ThemeToggle />
        </div>

        <div className="pm-shell__actions">
          <button
            type="button"
            className="as-btn as-btn--secondary as-btn--sm"
            aria-pressed={isPaused}
            onClick={onTogglePaused}
          >
            {isPaused ? <PlayIcon aria-hidden="true" /> : <PauseIcon aria-hidden="true" />}
            <span className="pm-btn-label">{isPaused ? 'Resume' : 'Pause'}</span>
          </button>
          <button
            type="button"
            className="as-btn as-btn--secondary as-btn--sm"
            aria-busy={isRefreshing}
            disabled={isRefreshing}
            onClick={onRefresh}
          >
            <RefreshCwIcon
              className={isRefreshing ? 'pm-spin' : undefined}
              aria-hidden="true"
            />
            <span className="pm-btn-label">Refresh</span>
          </button>
        </div>
      </div>
    </header>
  )
}
