import { describe, expect, it } from 'vitest'

import {
  buildProjectDetailHash,
  buildProjectOverviewHash,
  parseDashboardRoute,
} from '@/dashboard-route'

describe('dashboard hash routes', () => {
  it('keeps Processes as the default route', () => {
    expect(parseDashboardRoute('')).toMatchObject({ kind: 'processes' })
    expect(parseDashboardRoute('#/')).toMatchObject({ kind: 'processes' })
    expect(parseDashboardRoute('#/processes')).toMatchObject({
      kind: 'processes',
    })
  })

  it('round-trips filters into a shareable projects hash', () => {
    const hash = buildProjectOverviewHash({
      workspace: 'prod',
      status: 'active',
      stage: 'build',
      attention: 'yes',
      query: 'planning dashboard',
    })

    expect(hash).toBe(
      '#/projects?workspace=prod&status=active&stage=build&attention=yes&q=planning+dashboard',
    )
    expect(parseDashboardRoute(hash)).toEqual({
      kind: 'projects',
      key: 'projects',
      filters: {
        workspace: 'prod',
        status: 'active',
        stage: 'build',
        attention: 'yes',
        query: 'planning dashboard',
      },
    })
  })

  it('encodes project identities and rejects malformed routes', () => {
    const hash = buildProjectDetailHash('personal tools', 'pm/next')
    expect(hash).toBe('#/projects/personal%20tools/pm%2Fnext')
    expect(parseDashboardRoute(hash)).toMatchObject({
      kind: 'project',
      workspace: 'personal tools',
      project: 'pm/next',
    })
    expect(parseDashboardRoute('#/projects/%E0%A4%A/pm')).toMatchObject({
      kind: 'not_found',
    })
    expect(parseDashboardRoute('#/unknown')).toMatchObject({
      kind: 'not_found',
    })
  })

  it('falls back to safe filter defaults for unsupported query values', () => {
    expect(
      parseDashboardRoute(
        '#/projects?status=shipping&stage=done&attention=maybe',
      ),
    ).toMatchObject({
      kind: 'projects',
      filters: {
        status: 'all',
        stage: 'all',
        attention: 'all',
      },
    })
  })
})
