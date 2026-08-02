import type {
  ChangeSummary,
  ProjectPortfolioEntry,
  TaskProgress,
} from '@/dashboard-projects'

export function humanizeState(value: string): string {
  return value
    .split('_')
    .map((part) => `${part.charAt(0).toUpperCase()}${part.slice(1)}`)
    .join(' ')
}

export function formatTimestamp(value?: string): string {
  if (!value) {
    return 'Not available'
  }

  return new Intl.DateTimeFormat('en-US', {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(new Date(value))
}

export function taskProgressText(tasks?: TaskProgress): string {
  if (!tasks || tasks.total === 0) {
    return 'No tasks'
  }
  return `${tasks.completed} / ${tasks.total}`
}

export function changeValidationSummary(
  changes: ChangeSummary[],
): 'valid' | 'invalid' | 'unavailable' | 'no_active_changes' {
  if (changes.length === 0) {
    return 'no_active_changes'
  }
  if (changes.some((change) => change.validation === 'invalid')) {
    return 'invalid'
  }
  if (changes.every((change) => change.validation === 'valid')) {
    return 'valid'
  }
  return 'unavailable'
}

export function projectStackSummary(project: ProjectPortfolioEntry): string {
  const profile = project.technical_profile
  const pairs: string[] = []
  const addPair = (language?: string, framework?: string) => {
    const pair = [language, framework].filter(Boolean).join(' / ')
    if (pair && !pairs.includes(pair)) {
      pairs.push(pair)
    }
  }

  addPair(profile.language, profile.framework)
  for (const service of [...profile.services].sort(
    (left, right) =>
      Number(Boolean(right.primary)) - Number(Boolean(left.primary)),
  )) {
    addPair(service.language, service.framework)
  }

  return pairs.slice(0, 2).join(' · ') || humanizeState(profile.state)
}
