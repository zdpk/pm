import SearchIcon from 'lucide-react/dist/esm/icons/search'
import SearchXIcon from 'lucide-react/dist/esm/icons/search-x'

import {
  projectNeedsAttention,
  type ProjectPortfolioEntry,
} from '@/dashboard-projects'
import {
  buildProjectDetailHash,
  buildProjectOverviewHash,
  DEFAULT_PROJECT_FILTERS,
  type ProjectFilters,
} from '@/dashboard-route'
import {
  changeValidationSummary,
  humanizeState,
  projectStackSummary,
  taskProgressText,
} from '@/project-display'
import { filterProjects } from '@/project-filter'
import { Freshness, StateBadge } from '@/project-ui'
import { Select, type SelectOption } from '@/select'

function updateFilters(
  filters: ProjectFilters,
  historyMode: 'push' | 'replace' = 'push',
) {
  const nextHash = buildProjectOverviewHash(filters)
  if (window.location.hash === nextHash) {
    return
  }

  if (historyMode === 'replace') {
    const oldURL = window.location.href
    window.history.replaceState(window.history.state, '', nextHash)
    window.dispatchEvent(
      new HashChangeEvent('hashchange', {
        oldURL,
        newURL: window.location.href,
      }),
    )
    return
  }

  window.location.hash = nextHash
}

const STATUS_OPTIONS: SelectOption[] = [
  { value: 'all', label: 'All statuses' },
  { value: 'active', label: 'Active' },
  { value: 'paused', label: 'Paused' },
  { value: 'archived', label: 'Archived' },
  { value: 'not_configured', label: 'Not configured' },
]

const STAGE_OPTIONS: SelectOption[] = [
  { value: 'all', label: 'All stages' },
  { value: 'discovery', label: 'Discovery' },
  { value: 'planning', label: 'Planning' },
  { value: 'build', label: 'Build' },
  { value: 'operate', label: 'Operate' },
  { value: 'sunset', label: 'Sunset' },
  { value: 'not_configured', label: 'Not configured' },
]

const ATTENTION_OPTIONS: SelectOption[] = [
  { value: 'all', label: 'All projects' },
  { value: 'yes', label: 'Needs attention' },
  { value: 'no', label: 'No attention' },
]

function ProjectFiltersBar({
  filters,
  projects,
  resultCount,
}: {
  filters: ProjectFilters
  projects: ProjectPortfolioEntry[]
  resultCount: number
}) {
  // Facet counts come from the snapshot the client already holds, so they are
  // exact rather than a server estimate. Native <select> could not show them.
  const workspaceOptions: SelectOption[] = [
    { value: 'all', label: 'All workspaces', count: projects.length },
    ...[...new Set(projects.map((project) => project.workspace))]
      .sort()
      .map((workspace) => ({
        value: workspace,
        label: workspace,
        count: projects.filter((project) => project.workspace === workspace)
          .length,
      })),
  ]

  const hasFilters =
    filters.workspace !== 'all' ||
    filters.status !== 'all' ||
    filters.stage !== 'all' ||
    filters.attention !== 'all' ||
    Boolean(filters.query)

  return (
    <div className="pm-filters">
      <div className="pm-filters__row">
        <Select
          label="Workspace"
          value={filters.workspace}
          options={workspaceOptions}
          onChange={(workspace) => updateFilters({ ...filters, workspace })}
        />
        <Select
          label="Product status"
          value={filters.status}
          options={STATUS_OPTIONS}
          onChange={(status) =>
            updateFilters({
              ...filters,
              status: status as ProjectFilters['status'],
            })
          }
        />
        <Select
          label="Stage"
          value={filters.stage}
          options={STAGE_OPTIONS}
          onChange={(stage) =>
            updateFilters({
              ...filters,
              stage: stage as ProjectFilters['stage'],
            })
          }
        />
        <Select
          label="Attention"
          value={filters.attention}
          options={ATTENTION_OPTIONS}
          onChange={(attention) =>
            updateFilters({
              ...filters,
              attention: attention as ProjectFilters['attention'],
            })
          }
        />
        <label className="as-search">
          <SearchIcon aria-hidden="true" />
          <input
            type="search"
            aria-label="Search"
            placeholder="Search projects"
            value={filters.query}
            onChange={(event) =>
              updateFilters({ ...filters, query: event.target.value }, 'replace')
            }
          />
        </label>
      </div>

      <div className="pm-filters__result">
        <p aria-live="polite">
          Showing <strong>{resultCount}</strong> of{' '}
          <strong>{projects.length}</strong> projects
        </p>
        {hasFilters ? (
          <button
            type="button"
            className="as-btn as-btn--ghost as-btn--sm"
            onClick={() => updateFilters(DEFAULT_PROJECT_FILTERS)}
          >
            Clear filters
          </button>
        ) : null}
      </div>
    </div>
  )
}

/**
 * A monogram, not an avatar: aster's .as-avatar is a filled circle for people,
 * and a project is a hairline box — the system's container shape.
 */
function ProjectIdentity({
  project,
  withStack,
}: {
  project: ProjectPortfolioEntry
  withStack?: boolean
}) {
  const initials = project.product.name
    .split(/[\s_-]+/)
    .slice(0, 2)
    .map((part) => part.charAt(0))
    .join('')
    .toUpperCase()

  return (
    <span className="pm-identity">
      <span className="pm-monogram" aria-hidden="true">
        {initials || project.project.charAt(0).toUpperCase()}
      </span>
      <span style={{ minWidth: 0 }}>
        <span className="pm-identity__name">{project.product.name}</span>
        <span className="pm-identity__path">
          {project.workspace} / {project.project}
          {withStack ? ` · ${projectStackSummary(project)}` : null}
        </span>
      </span>
    </span>
  )
}

/**
 * One chip per active change, id left and task ratio right. Change ids are
 * unpredictably long and the ratio is what gets scanned, so the id truncates
 * and the ratio never does.
 *
 * Capped at three. A real portfolio has projects carrying fifteen open changes
 * at once, and fifteen stacked chips make one row four hundred pixels tall —
 * it stops being a table. The heading above already gives the true count and
 * the project's own page lists every change, so the cap hides nothing that is
 * not one click away.
 */
const VISIBLE_CHANGES = 3

function TaskRatios({ project }: { project: ProjectPortfolioEntry }) {
  const changes = project.planning.active_changes
  if (changes.length === 0) {
    return <span className="as-quiet">No active changes</span>
  }

  const hidden = changes.length - VISIBLE_CHANGES

  return (
    <span className="pm-changes">
      <span className="pm-changes__count">
        {changes.length} active {changes.length === 1 ? 'change' : 'changes'}
      </span>
      {changes.slice(0, VISIBLE_CHANGES).map((change) => (
        <span
          className="pm-change-chip"
          key={change.id}
          title={`${change.id}: ${taskProgressText(change.tasks)} tasks`}
        >
          <span className="pm-change-chip__id">{change.id}</span>
          <span className="pm-change-chip__ratio">
            {taskProgressText(change.tasks)}
          </span>
        </span>
      ))}
      {hidden > 0 ? <span className="pm-changes__more">+{hidden} more</span> : null}
    </span>
  )
}

function ProjectsDesktopTable({
  projects,
}: {
  projects: ProjectPortfolioEntry[]
}) {
  return (
    <div className="as-table-wrap pm-desktop-only">
      <table className="as-table pm-portfolio">
        <thead>
          <tr>
            <th>Project</th>
            <th>Product</th>
            <th>PRD</th>
            <th>Planning</th>
            <th>Active changes</th>
            <th>Validation</th>
            <th>Updated</th>
            <th>Attention</th>
          </tr>
        </thead>
        <tbody>
          {projects.map((project) => {
            const validation = changeValidationSummary(
              project.planning.active_changes,
            )
            const attention = projectNeedsAttention(project)
            return (
              <tr key={project.id}>
                <td>
                  <a
                    className="pm-identity-link"
                    href={buildProjectDetailHash(
                      project.workspace,
                      project.project,
                    )}
                    aria-label={`Open ${project.product.name} project details`}
                  >
                    <ProjectIdentity project={project} withStack />
                  </a>
                  <p
                    className="pm-summary"
                    title={project.product.summary}
                  >
                    {project.product.summary ?? 'No product summary'}
                  </p>
                </td>
                <td>
                  <span className="pm-cell-stack">
                    <StateBadge
                      state={project.product.status ?? project.product.state}
                    />
                    <span className="pm-cell-note">
                      {project.product.stage
                        ? humanizeState(project.product.stage)
                        : humanizeState(project.product.state)}
                    </span>
                  </span>
                </td>
                <td>
                  <span className="pm-cell-stack">
                    <StateBadge state={project.prd.state} />
                    {project.prd.path ? (
                      <span className="pm-cell-note pm-cell-note--mono">
                        {project.prd.path}
                      </span>
                    ) : null}
                  </span>
                </td>
                <td>
                  <StateBadge state={project.planning.state} />
                </td>
                <td>
                  <TaskRatios project={project} />
                </td>
                <td>
                  <StateBadge state={validation} />
                </td>
                <td className="as-muted pm-col-updated">
                  <Freshness value={project.freshness} />
                </td>
                <td>
                  {attention ? (
                    <span className="as-status as-status--danger">Review</span>
                  ) : (
                    <span className="as-status">None</span>
                  )}
                </td>
              </tr>
            )
          })}
        </tbody>
      </table>
    </div>
  )
}

function ProjectCard({ project }: { project: ProjectPortfolioEntry }) {
  const validation = changeValidationSummary(project.planning.active_changes)
  const attention = projectNeedsAttention(project)

  return (
    <a
      className="pm-project-card"
      href={buildProjectDetailHash(project.workspace, project.project)}
      aria-label={`Open ${project.product.name} project details`}
    >
      <ProjectIdentity project={project} />
      {project.product.summary ? (
        <p className="pm-summary" style={{ margin: 0 }}>
          {project.product.summary}
        </p>
      ) : null}
      <dl className="as-dl">
        <dt>Product</dt>
        <dd>
          <StateBadge state={project.product.status ?? project.product.state} />
        </dd>
        <dt>Stack</dt>
        <dd>{projectStackSummary(project)}</dd>
        <dt>PRD</dt>
        <dd>
          <StateBadge state={project.prd.state} />
        </dd>
        <dt>Planning</dt>
        <dd>
          <StateBadge state={project.planning.state} />
        </dd>
        <dt>Validation</dt>
        <dd>
          <StateBadge state={validation} />
        </dd>
        <dt>Delivery</dt>
        <dd>
          <TaskRatios project={project} />
        </dd>
      </dl>
      <span className="pm-project-card__foot">
        <span className="as-muted">
          <Freshness value={project.freshness} prefix="Updated " />
        </span>
        {attention ? (
          <span className="as-status as-status--danger">Needs attention</span>
        ) : (
          <span className="as-status">No attention</span>
        )}
      </span>
    </a>
  )
}

function ProjectsMobileGrid({
  projects,
}: {
  projects: ProjectPortfolioEntry[]
}) {
  return (
    <div className="pm-project-cards pm-mobile-only">
      {projects.map((project) => (
        <ProjectCard project={project} key={project.id} />
      ))}
    </div>
  )
}

/**
 * The empty state names the constraints. "No results" alone makes the reader
 * undo four filters one at a time to find which one did it.
 */
function FilteredEmpty({ filters }: { filters: ProjectFilters }) {
  const applied = [
    filters.workspace !== 'all' ? `workspace ${filters.workspace}` : null,
    filters.status !== 'all' ? `status ${humanizeState(filters.status)}` : null,
    filters.stage !== 'all' ? `stage ${humanizeState(filters.stage)}` : null,
    filters.attention !== 'all'
      ? `attention ${humanizeState(filters.attention)}`
      : null,
    filters.query ? `the search “${filters.query}”` : null,
  ].filter(Boolean)

  return (
    <div className="pm-empty-wrap">
      <div className="as-empty">
        <SearchXIcon size={20} aria-hidden="true" />
        <p className="as-empty__title">No projects match these filters.</p>
        <p className="as-empty__hint">
          {applied.length > 0
            ? `${applied.join(', ')} ${applied.length === 1 ? 'is' : 'are'} applied together.`
            : 'The portfolio is empty.'}
        </p>
        <button
          type="button"
          className="as-btn as-btn--secondary as-btn--sm"
          onClick={() => updateFilters(DEFAULT_PROJECT_FILTERS)}
        >
          Clear filters
        </button>
      </div>
    </div>
  )
}

export function ProjectsOverview({
  projects,
  filters,
}: {
  projects: ProjectPortfolioEntry[]
  filters: ProjectFilters
}) {
  const filteredProjects = filterProjects(projects, filters)

  return (
    <section className="pm-section">
      <ProjectFiltersBar
        filters={filters}
        projects={projects}
        resultCount={filteredProjects.length}
      />
      {filteredProjects.length > 0 ? (
        <>
          <ProjectsDesktopTable projects={filteredProjects} />
          <ProjectsMobileGrid projects={filteredProjects} />
        </>
      ) : (
        <FilteredEmpty filters={filters} />
      )}
    </section>
  )
}
