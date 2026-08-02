import {
  projectNeedsAttention,
  type ProjectPortfolioEntry,
} from '@/dashboard-projects'
import type { ProjectFilters } from '@/dashboard-route'

function normalizedSearchText(project: ProjectPortfolioEntry): string {
  return [
    project.workspace,
    project.project,
    project.product.name,
    project.product.summary,
    project.product.kind,
    project.product.status,
    project.product.stage,
    project.technical_profile.language,
    project.technical_profile.framework,
    ...project.technical_profile.services.flatMap((service) => [
      service.id,
      service.language,
      service.framework,
    ]),
    ...project.planning.capabilities.map((capability) => capability.id),
    ...project.planning.active_changes.map((change) => change.id),
  ]
    .filter(Boolean)
    .join(' ')
    .toLocaleLowerCase()
}

export function filterProjects(
  projects: ProjectPortfolioEntry[],
  filters: ProjectFilters,
): ProjectPortfolioEntry[] {
  const query = filters.query.trim().toLocaleLowerCase()
  return projects.filter((project) => {
    const status = project.product.status ?? 'not_configured'
    const stage = project.product.stage ?? 'not_configured'
    const needsAttention = projectNeedsAttention(project)

    return (
      (filters.workspace === 'all' ||
        project.workspace === filters.workspace) &&
      (filters.status === 'all' || status === filters.status) &&
      (filters.stage === 'all' || stage === filters.stage) &&
      (filters.attention === 'all' ||
        (filters.attention === 'yes' && needsAttention) ||
        (filters.attention === 'no' && !needsAttention)) &&
      (!query || normalizedSearchText(project).includes(query))
    )
  })
}
