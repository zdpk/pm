import ArchiveIcon from 'lucide-react/dist/esm/icons/archive'
import ArrowLeftIcon from 'lucide-react/dist/esm/icons/arrow-left'
import BoxesIcon from 'lucide-react/dist/esm/icons/boxes'
import BuildingIcon from 'lucide-react/dist/esm/icons/building-2'
import FileCheckIcon from 'lucide-react/dist/esm/icons/file-check-2'
import FileTextIcon from 'lucide-react/dist/esm/icons/file-text'
import GitPullRequestIcon from 'lucide-react/dist/esm/icons/git-pull-request'

import {
  type ArtifactReadiness,
  type ChangeSummary,
  type ProjectPortfolioEntry,
  type ServiceTechnicalSummary,
} from '@/dashboard-projects'
import {
  formatTimestamp,
  humanizeState,
  taskProgressText,
} from '@/project-display'
import { Diagnostics, Freshness, StateBadge } from '@/project-ui'

function PanelHead({
  id,
  icon,
  title,
  children,
}: {
  id: string
  icon: React.ReactNode
  title: string
  children?: React.ReactNode
}) {
  return (
    <div className="pm-panel__head">
      <h2 id={id} className="pm-panel__title">
        {icon}
        {title}
      </h2>
      {children ? <p>{children}</p> : null}
    </div>
  )
}

function DetailHeader({ project }: { project: ProjectPortfolioEntry }) {
  return (
    <>
      <nav className="as-breadcrumb" aria-label="Breadcrumb">
        <a href="#/projects">
          <ArrowLeftIcon className="pm-icon" size={13} aria-hidden="true" />
          Projects
        </a>
        <span>/</span>
        <span aria-current="page">{project.product.name}</span>
      </nav>

      <header className="pm-detail__head">
        <div className="pm-detail__title">
          <h1 id="page-title" tabIndex={-1}>
            {project.product.name}
          </h1>
          <StateBadge
            state={project.product.status ?? project.product.state}
          />
        </div>
        <p className="pm-detail__lead">
          {project.product.summary ??
            'This project does not have a configured product summary.'}
        </p>
        <p className="pm-detail__meta">
          <span>
            <BuildingIcon className="pm-icon" size={13} aria-hidden="true" />{' '}
            Workspace <strong>{project.workspace}</strong>
          </span>
          <span>
            Project <strong>{project.project}</strong>
          </span>
          <span>
            Last updated <Freshness value={project.freshness} />
          </span>
        </p>
      </header>

      {/* A 1px gap over a hairline background draws the grid, so no cell needs
          a border of its own. */}
      <dl className="as-stats">
        <div className="as-stat">
          <div className="as-stat__key">Stage</div>
          <div className="pm-stat-text">
            {project.product.stage
              ? humanizeState(project.product.stage)
              : 'Not configured'}
          </div>
        </div>
        <div className="as-stat">
          <div className="as-stat__key">Kind</div>
          <div className="pm-stat-text">
            {project.product.kind
              ? humanizeState(project.product.kind)
              : 'Not configured'}
          </div>
        </div>
        <div className="as-stat">
          <div className="as-stat__key">PRD</div>
          <div className="pm-stat-badge">
            <StateBadge state={project.prd.state} />
            {project.prd.path ? (
              <span className="as-mono as-quiet" title={project.prd.path}>
                {project.prd.path}
              </span>
            ) : null}
          </div>
        </div>
        <div className="as-stat">
          <div className="as-stat__key">Effective root</div>
          <div className="pm-stat-badge">
            <StateBadge state={project.root_state} />
          </div>
        </div>
      </dl>
    </>
  )
}

function ProductBrief({ project }: { project: ProjectPortfolioEntry }) {
  return (
    <section className="pm-panel" aria-labelledby="brief-title">
      <PanelHead
        id="brief-title"
        icon={<FileTextIcon className="pm-icon" size={16} aria-hidden="true" />}
        title="Product brief"
      >
        Durable product intent and its canonical PRD pointer.
      </PanelHead>
      <p className="pm-panel__lead">
        {project.product.summary ??
          'No product summary is available. Add a valid product descriptor to describe the project intent.'}
      </p>
      <dl className="as-dl">
        <dt>Descriptor</dt>
        <dd>
          <StateBadge state={project.product.state} />
        </dd>
        <dt>Source</dt>
        <dd>{humanizeState(project.product.source)}</dd>
        <dt>Lifecycle</dt>
        <dd>
          {project.product.status ? (
            <StateBadge state={project.product.status} />
          ) : (
            <span className="as-quiet">Not configured</span>
          )}
        </dd>
        <dt>PRD state</dt>
        <dd>
          <StateBadge state={project.prd.state} />
        </dd>
        <dt>PRD path</dt>
        <dd>
          <span className="as-mono">
            {project.prd.path ?? 'Not configured'}
          </span>
        </dd>
        <dt>PRD updated</dt>
        <dd>
          <Freshness value={project.prd.source_modified_at} />
        </dd>
      </dl>
    </section>
  )
}

function ServiceRow({ service }: { service: ServiceTechnicalSummary }) {
  return (
    <li>
      <span>
        <span className="pm-services__id">
          {service.id}
          {service.primary ? <span className="as-badge">Primary</span> : null}
        </span>
        <span className="pm-services__dir">{service.directory || '.'}</span>
      </span>
      <span className="pm-services__stack">
        {[service.language, service.framework].filter(Boolean).join(' / ')}
      </span>
      <span className="as-quiet pm-services__port">
        {service.port_kind ? humanizeState(service.port_kind) : 'No stable port'}
      </span>
    </li>
  )
}

function StackAndStandards({ project }: { project: ProjectPortfolioEntry }) {
  const profile = project.technical_profile
  return (
    <section className="pm-panel" aria-labelledby="stack-title">
      <PanelHead
        id="stack-title"
        icon={<BoxesIcon className="pm-icon" size={16} aria-hidden="true" />}
        title="Stack and standards"
      >
        Recorded technical configuration and available PM guidance.
      </PanelHead>
      <dl className="as-dl">
        <dt>Profile</dt>
        <dd>
          <StateBadge state={profile.state} />
        </dd>
        <dt>Source</dt>
        <dd>{profile.source ? humanizeState(profile.source) : 'Not available'}</dd>
        <dt>Language</dt>
        <dd>{profile.language ?? 'Service-specific'}</dd>
        <dt>Framework</dt>
        <dd>{profile.framework ?? 'Service-specific'}</dd>
        <dt>Config</dt>
        <dd>
          <span className="as-mono">
            {profile.config_version ? `v${profile.config_version}` : '—'}
          </span>
        </dd>
        <dt>Updated</dt>
        <dd>
          <Freshness value={profile.source_modified_at} />
        </dd>
      </dl>

      <div>
        <p className="pm-subhead">Standards references</p>
        <dl className="as-dl pm-subdl">
          <dt>PM guide</dt>
          <dd>
            {profile.guide ? (
              <>
                <span className="as-mono">{profile.guide.id}</span>
                <StateBadge
                  state={profile.guide.available ? 'available' : 'missing'}
                />
              </>
            ) : (
              <span className="as-quiet">Not recorded</span>
            )}
          </dd>
          <dt>Repo spec</dt>
          <dd>
            {profile.repo_spec ? (
              <span className="as-mono">
                {profile.repo_spec.id} · v{profile.repo_spec.version}
              </span>
            ) : (
              <span className="as-quiet">Not recorded</span>
            )}
          </dd>
        </dl>
        <p className="pm-panel__note">
          Availability and recorded application are shown separately; they are
          not a standards-compliance claim.
        </p>
      </div>

      <div>
        <p className="pm-subhead">Services ({profile.services.length})</p>
        {profile.services.length > 0 ? (
          <ul className="pm-services">
            {profile.services.map((service) => (
              <ServiceRow service={service} key={service.id} />
            ))}
          </ul>
        ) : (
          <p className="as-quiet pm-panel__note">
            No service-level technical profile is available.
          </p>
        )}
      </div>
    </section>
  )
}

/**
 * The composite verdict first, then the four artifacts it was derived from, so
 * a scan of the verdict and a check of the reasoning read off the same row.
 * `Not ready` is tentative, not negative — a missing artifact is absent, not
 * broken; only `invalid` and `unreadable` earn danger ink.
 */
function ArtifactStates({ readiness }: { readiness?: ArtifactReadiness }) {
  if (!readiness) {
    return <span className="as-quiet">Not derived</span>
  }

  return (
    <span className="pm-readiness">
      <StateBadge
        state={readiness.ready ? 'ready' : 'not_ready'}
        label={readiness.ready ? 'Ready' : 'Not ready'}
      />
      {(
        [
          ['Proposal', readiness.proposal],
          ['Design', readiness.design],
          ['Tasks', readiness.tasks],
          ['Specs', readiness.specs],
        ] as const
      ).map(([label, state]) => (
        <StateBadge
          key={label}
          state={state}
          label={`${label}: ${humanizeState(state)}`}
        />
      ))}
    </span>
  )
}

function changeOutcome(change: ChangeSummary): string {
  if (
    change.delivery === 'tasks_complete' &&
    change.validation === 'unavailable'
  ) {
    return 'Tasks complete; validation unavailable'
  }
  if (change.delivery === 'tasks_complete' && change.validation === 'invalid') {
    return 'Tasks complete; validation invalid'
  }
  if (change.archive_candidate) {
    return 'Archive candidate'
  }
  return change.delivery
    ? humanizeState(change.delivery)
    : 'Delivery state not derived'
}

function ChangeItem({ change }: { change: ChangeSummary }) {
  return (
    <article className="pm-change">
      <div className="pm-change__grid">
        <div style={{ minWidth: 0 }}>
          <h3 className="pm-change__id">
            <GitPullRequestIcon className="pm-icon" size={13} aria-hidden="true" />
            <span>{change.id}</span>
            {/* The only ink-filled badge in the system: the one item that asks
                for a human decision. */}
            {change.archive_candidate ? (
              <span className="as-badge as-badge--solid">Archive candidate</span>
            ) : null}
          </h3>
          <p className="pm-change__schema">
            {change.schema ? `Schema: ${change.schema}` : 'Schema unavailable'}
          </p>
          <p className="pm-change__outcome">{changeOutcome(change)}</p>
        </div>
        <div>
          <p className="pm-subhead">Planning readiness</p>
          <ArtifactStates readiness={change.readiness} />
        </div>
        <div>
          <p className="pm-subhead">Tasks</p>
          <p className="pm-change__tasks as-mono">
            {taskProgressText(change.tasks)}
          </p>
        </div>
        <div>
          <p className="pm-subhead">Validation</p>
          <p className="pm-change__validation">
            <StateBadge state={change.validation} />
          </p>
        </div>
      </div>
      {/* Freshness sits below a rule because it is a claim about the file on
          disk, not about the change. */}
      <div className="pm-change__foot">
        Source updated: <Freshness value={change.source_modified_at} />
      </div>
      {change.diagnostics.length > 0 ? (
        <div className="pm-change__diagnostics">
          <Diagnostics
            diagnostics={change.diagnostics}
            title={`${change.id} diagnostics`}
            compact
          />
        </div>
      ) : null}
    </article>
  )
}

function ActiveChanges({ project }: { project: ProjectPortfolioEntry }) {
  const planning = project.planning
  return (
    <section className="pm-panel" aria-labelledby="changes-title">
      <PanelHead
        id="changes-title"
        icon={
          <GitPullRequestIcon className="pm-icon" size={16} aria-hidden="true" />
        }
        title="Active changes"
      />
      <p className="pm-panel__meta">
        <StateBadge state={planning.state} />
        {planning.provider
          ? `${humanizeState(planning.provider)} · ${humanizeState(planning.source ?? 'configured')}`
          : 'No planning provider configured'}
      </p>
      <Diagnostics
        diagnostics={planning.diagnostics}
        title="Planning diagnostics"
      />
      {planning.active_changes.length > 0 ? (
        planning.active_changes.map((change) => (
          <ChangeItem change={change} key={change.id} />
        ))
      ) : (
        <div className="as-empty">
          <p className="as-empty__title">No active changes</p>
          <p className="as-empty__hint">
            {planning.state === 'not_configured'
              ? 'Planning is not configured for this project.'
              : 'No active planning changes were found.'}
          </p>
        </div>
      )}
    </section>
  )
}

function CurrentSpecs({ project }: { project: ProjectPortfolioEntry }) {
  const capabilities = project.planning.capabilities
  return (
    <section className="pm-panel" aria-labelledby="specs-title">
      <PanelHead
        id="specs-title"
        icon={<FileCheckIcon className="pm-icon" size={16} aria-hidden="true" />}
        title="Current specs"
      >
        Current capability contracts discovered from the planning provider.
      </PanelHead>
      {capabilities.length > 0 ? (
        <ul className="pm-list">
          {capabilities.map((capability) => (
            <li key={capability.id}>
              <span className="pm-list__stack">
                <span className="pm-list__row">
                  <span style={{ minWidth: 0 }}>
                    <span className="pm-list__id">{capability.id}</span>
                    <span className="pm-list__note">
                      Source updated:{' '}
                      <Freshness value={capability.source_modified_at} />
                    </span>
                  </span>
                  <StateBadge state={capability.spec} />
                </span>
                {capability.diagnostics.length > 0 ? (
                  <Diagnostics
                    diagnostics={capability.diagnostics}
                    title={`${capability.id} diagnostics`}
                    compact
                  />
                ) : null}
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <div className="as-empty">
          <p className="as-empty__title">No current specs are available.</p>
        </div>
      )}
    </section>
  )
}

function ArchivedChanges({ project }: { project: ProjectPortfolioEntry }) {
  const planning = project.planning
  return (
    <section className="pm-panel" aria-labelledby="archived-title">
      <PanelHead
        id="archived-title"
        icon={<ArchiveIcon className="pm-icon" size={16} aria-hidden="true" />}
        title="Archived changes"
      >
        {`${planning.archived_count} archived ${
          planning.archived_count === 1 ? 'change' : 'changes'
        } recorded.`}
      </PanelHead>
      {planning.archived_changes.length > 0 ? (
        <ul className="pm-list">
          {planning.archived_changes.map((change) => (
            <li key={change.id}>
              <span className="pm-list__id">{change.id}</span>
              <span className="as-muted pm-list__note">
                Archived source updated:{' '}
                <Freshness value={change.source_modified_at} />
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <div className="as-empty">
          <p className="as-empty__title">No archived changes are available.</p>
        </div>
      )}
    </section>
  )
}

export function ProjectDetail({
  project,
}: {
  project: ProjectPortfolioEntry
}) {
  return (
    <div className="pm-detail">
      <DetailHeader project={project} />
      <Diagnostics
        diagnostics={project.diagnostics}
        title="Project diagnostics"
      />
      <div className="pm-detail__cols">
        <div className="pm-detail__column">
          <ProductBrief project={project} />
          <ActiveChanges project={project} />
          <CurrentSpecs project={project} />
          <ArchivedChanges project={project} />
        </div>
        <div className="pm-detail__column pm-detail__column--aside">
          <StackAndStandards project={project} />
        </div>
      </div>
      <p className="pm-footnote">
        Latest recognized source update: {formatTimestamp(project.freshness)}.
        This view is read-only and does not infer merged, deployed, or released
        state.
      </p>
    </div>
  )
}
