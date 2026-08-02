import CircleAlertIcon from 'lucide-react/dist/esm/icons/circle-alert'
import FolderKanbanIcon from 'lucide-react/dist/esm/icons/folder-kanban'
import RefreshCwIcon from 'lucide-react/dist/esm/icons/refresh-cw'
import { useEffect } from 'react'

import type { ProjectPortfolioSnapshot } from '@/dashboard-projects'
import type { DashboardRoute } from '@/dashboard-route'
import { DashboardShell } from '@/dashboard-shell'
import { ProjectDetail } from '@/project-detail'
import { formatTimestamp } from '@/project-display'
import { Diagnostics } from '@/project-ui'
import { ProjectsOverview } from '@/projects-overview'
import { useProjects } from '@/use-projects'

type ProjectsRoute = Extract<
  DashboardRoute,
  { kind: 'projects' } | { kind: 'project' }
>

function ProjectsLoading({ detail }: { detail: boolean }) {
  return (
    <div aria-label="Projects loading" aria-busy="true" className="pm-section">
      <h1 id="page-title" className="as-sr-only" tabIndex={-1}>
        {detail ? 'Loading project details' : 'Loading project portfolio'}
      </h1>
      <div className="pm-page-head">
        <span className="as-skeleton" style={{ width: 210, height: 34 }} />
        <span className="as-skeleton" style={{ width: '100%', maxWidth: 620, height: 16 }} />
      </div>
      {detail ? (
        <div className="pm-detail__cols">
          <div className="pm-detail__column">
            {[0, 1, 2].map((item) => (
              <div className="pm-skeleton-card" key={item}>
                <span className="as-skeleton" style={{ width: 160, height: 20 }} />
                <span className="as-skeleton" style={{ width: '100%', height: 80 }} />
                <span className="as-skeleton" style={{ width: '100%', height: 96 }} />
              </div>
            ))}
          </div>
          <div className="pm-detail__column">
            <div className="pm-skeleton-card">
              <span className="as-skeleton" style={{ width: 190, height: 20 }} />
              <span className="as-skeleton" style={{ width: '100%', height: 260 }} />
            </div>
          </div>
        </div>
      ) : (
        <div className="pm-skeleton-rows">
          {[0, 1, 2, 3, 4].map((item) => (
            <div key={item}>
              <span className="as-skeleton" style={{ width: '100%', height: 44 }} />
            </div>
          ))}
        </div>
      )}
    </div>
  )
}

function EmptyState({
  icon,
  title,
  description,
  action,
}: {
  icon: React.ReactNode
  title: string
  description: string
  action?: React.ReactNode
}) {
  return (
    <div className="pm-empty-wrap">
      <div className="as-empty">
        {icon}
        <h1 id="page-title" className="as-empty__title" tabIndex={-1}>
          {title}
        </h1>
        <p className="as-empty__hint">{description}</p>
        {action}
      </div>
    </div>
  )
}

function ProjectsUnavailable({
  error,
  onRetry,
}: {
  error: string
  onRetry: () => void
}) {
  return (
    <EmptyState
      icon={<CircleAlertIcon size={20} aria-hidden="true" />}
      title="Project portfolio unavailable"
      description={error}
      action={
        <button
          type="button"
          className="as-btn as-btn--secondary as-btn--sm"
          onClick={onRetry}
        >
          <RefreshCwIcon aria-hidden="true" />
          Try again
        </button>
      }
    />
  )
}

function PortfolioEmpty() {
  return (
    <EmptyState
      icon={<FolderKanbanIcon size={20} aria-hidden="true" />}
      title="No managed projects"
      description="Projects registered in the PM manifest will appear here. This dashboard does not discover or register repositories."
    />
  )
}

function MissingProject({
  workspace,
  project,
}: {
  workspace: string
  project: string
}) {
  return (
    <EmptyState
      icon={<FolderKanbanIcon size={20} aria-hidden="true" />}
      title="Project not found"
      description={`No managed project matches ${workspace} / ${project} in this snapshot.`}
      action={
        <a className="as-btn as-btn--secondary as-btn--sm" href="#/projects">
          Return to projects
        </a>
      }
    />
  )
}

function StatusBanner({ children }: { children: React.ReactNode }) {
  return (
    <div className="as-alert as-alert--warn" role="status">
      <div>{children}</div>
    </div>
  )
}

function ProjectsPage({
  route,
  snapshot,
}: {
  route: ProjectsRoute
  snapshot: ProjectPortfolioSnapshot
}) {
  if (snapshot.projects.length === 0) {
    return <PortfolioEmpty />
  }

  if (route.kind === 'project') {
    const selected = snapshot.projects.find(
      (project) =>
        project.workspace === route.workspace &&
        project.project === route.project,
    )
    return selected ? (
      <ProjectDetail project={selected} />
    ) : (
      <MissingProject workspace={route.workspace} project={route.project} />
    )
  }

  return (
    <>
      <div className="pm-page-head">
        <h1 id="page-title" tabIndex={-1}>
          Projects
        </h1>
        <p>
          Product intent, technical configuration, active plans, delivery,
          validation, and source freshness across the managed portfolio.
        </p>
      </div>
      <ProjectsOverview projects={snapshot.projects} filters={route.filters} />
      <p className="pm-footnote">
        Portfolio snapshot generated {formatTimestamp(snapshot.generated_at)}.
        This view is read-only.
      </p>
    </>
  )
}

export function ProjectsView({ route }: { route: ProjectsRoute }) {
  const {
    data,
    error,
    isLoading,
    isRefreshing,
    isPaused,
    refresh,
    togglePaused,
  } = useProjects()

  useEffect(() => {
    const timer = window.setTimeout(() => {
      document.getElementById('page-title')?.focus({ preventScroll: true })
    })
    return () => window.clearTimeout(timer)
  }, [isLoading, route.key])

  return (
    <>
      <DashboardShell
        activeView="projects"
        summaryLabel="Project portfolio"
        metrics={
          data
            ? [
                { label: 'projects', value: data.summary.project_count },
                { label: 'configured', value: data.summary.configured_count },
                {
                  label: 'active changes',
                  value: data.summary.active_change_count,
                },
                {
                  label: 'need attention',
                  value: data.summary.attention_count,
                  attention: true,
                },
              ]
            : null
        }
        isPaused={isPaused}
        isRefreshing={isRefreshing}
        onTogglePaused={togglePaused}
        onRefresh={() => void refresh({ revalidate: true })}
      />
      <main className="pm-main">
        {error && data ? (
          <StatusBanner>
            <span className="as-alert__title">Latest refresh failed.</span>{' '}
            Showing the most recent successful snapshot. <span>{error}</span>
          </StatusBanner>
        ) : null}
        {data?.stale ? (
          <StatusBanner>
            <span className="as-alert__title">Stale portfolio snapshot.</span>{' '}
            The last successful scan was generated{' '}
            {formatTimestamp(data.generated_at)}.
          </StatusBanner>
        ) : null}
        {data ? (
          <Diagnostics
            diagnostics={data.diagnostics}
            title="Portfolio diagnostics"
          />
        ) : null}
        {isLoading ? (
          <ProjectsLoading detail={route.kind === 'project'} />
        ) : error && !data ? (
          <ProjectsUnavailable
            error={error}
            onRetry={() => void refresh({ revalidate: true })}
          />
        ) : data ? (
          <ProjectsPage route={route} snapshot={data} />
        ) : null}
      </main>
    </>
  )
}
