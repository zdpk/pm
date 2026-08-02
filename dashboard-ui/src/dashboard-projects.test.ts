import { describe, expect, it } from 'vitest'

import {
  parseProjectPortfolioSnapshot,
  projectNeedsAttention,
} from '@/dashboard-projects'
import {
  makeProject,
  PROJECT_FIXTURE,
  projectSnapshot,
} from '@/projects.test-fixtures'

function mutableSnapshot(): Record<string, any> {
  return JSON.parse(
    JSON.stringify(projectSnapshot([PROJECT_FIXTURE])),
  ) as Record<string, any>
}

describe('project portfolio parser', () => {
  it('parses the versioned allowlist, drops unknown data, and sorts projects', () => {
    const raw = mutableSnapshot()
    raw.internal_token = 'do-not-keep'
    raw.projects[0].manifest_note = 'private note'
    raw.projects[0].product.raw_document = 'private body'
    raw.projects.unshift({
      ...raw.projects[0],
      id: 'alpha/another',
      workspace: 'alpha',
      project: 'another',
      product: {
        ...raw.projects[0].product,
        name: 'Another',
      },
    })
    raw.summary.project_count = 2
    raw.summary.configured_count = 2
    raw.summary.active_change_count = 2

    const result = parseProjectPortfolioSnapshot(raw)

    expect(result.projects.map((project) => project.id)).toEqual([
      'alpha/another',
      'personal/pm',
    ])
    expect(result).not.toHaveProperty('internal_token')
    expect(result.projects[1]).not.toHaveProperty('manifest_note')
    expect(result.projects[1].product).not.toHaveProperty('raw_document')
  })

  it('rejects unsupported versions, enum drift, invalid timestamps, and impossible task counts', () => {
    const unsupported = mutableSnapshot()
    unsupported.schema_version = 2
    expect(() => parseProjectPortfolioSnapshot(unsupported)).toThrow(
      'Unsupported projects schema version: 2.',
    )

    const invalidEnum = mutableSnapshot()
    invalidEnum.projects[0].product.status = 'shipping'
    expect(() => parseProjectPortfolioSnapshot(invalidEnum)).toThrow(
      'Projects response.projects[0].product.status has an unsupported value.',
    )

    const invalidTime = mutableSnapshot()
    invalidTime.generated_at = 'sometime'
    expect(() => parseProjectPortfolioSnapshot(invalidTime)).toThrow(
      'Projects response.generated_at must be an ISO-8601 timestamp.',
    )

    const invalidTasks = mutableSnapshot()
    invalidTasks.projects[0].planning.active_changes[0].tasks = {
      completed: 13,
      total: 12,
    }
    expect(() => parseProjectPortfolioSnapshot(invalidTasks)).toThrow(
      'completed cannot exceed',
    )
  })

  it('keeps optional nulls absent and derives attention only from scoped warning or error diagnostics', () => {
    const raw = mutableSnapshot()
    raw.projects[0].freshness = null
    raw.projects[0].technical_profile.guide = null
    raw.projects[0].planning.active_changes[0].tasks = null

    const parsed = parseProjectPortfolioSnapshot(raw)
    expect(parsed.projects[0].freshness).toBeUndefined()
    expect(parsed.projects[0].technical_profile.guide).toBeUndefined()
    expect(parsed.projects[0].planning.active_changes[0].tasks).toBeUndefined()
    expect(projectNeedsAttention(parsed.projects[0])).toBe(false)

    const warningProject = makeProject({
      diagnostics: [
        {
          code: 'product.invalid',
          severity: 'warning',
          message: 'The product descriptor needs review.',
        },
      ],
    })
    expect(projectNeedsAttention(warningProject)).toBe(true)
  })
})
