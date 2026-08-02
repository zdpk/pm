import {
  act,
  cleanup,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import App from '@/App'
import type { ProjectPortfolioSnapshot } from '@/dashboard-projects'
import {
  makeProject,
  PROJECT_FIXTURE,
  projectSnapshot,
} from '@/projects.test-fixtures'

function jsonResponse(data: unknown): Response {
  return {
    ok: true,
    json: async () => data,
  } as Response
}

function routeTo(hash: string) {
  window.history.replaceState(null, '', `/${hash}`)
}

describe('Projects dashboard', () => {
  beforeEach(() => {
    routeTo('#/projects')
    vi.stubGlobal('fetch', vi.fn())
  })

  afterEach(() => {
    cleanup()
    vi.useRealTimers()
    vi.restoreAllMocks()
    vi.unstubAllGlobals()
    routeTo('#/processes')
  })

  it('shows a route-specific loading state while the first portfolio scan is pending', () => {
    vi.mocked(fetch).mockReturnValue(new Promise(() => {}))

    render(<App />)

    expect(screen.getByLabelText('Projects loading')).toHaveAttribute(
      'aria-busy',
      'true',
    )
    expect(screen.getByRole('link', { name: 'Projects' })).toHaveAttribute(
      'aria-current',
      'page',
    )
    expect(fetch).toHaveBeenCalledWith(
      '/api/projects',
      expect.objectContaining({
        headers: { accept: 'application/json' },
      }),
    )
  })

  it('renders the portfolio, exact task ratios, accessible filters, and deep links', async () => {
    const korion = makeProject({
      id: 'prod/korion',
      workspace: 'prod',
      project: 'korion',
      product: {
        name: 'Korion',
        summary: 'Visual vocabulary learning.',
      },
      planning: {
        active_changes: [],
      },
      freshness: '2026-07-27T13:00:00Z',
    })
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([korion, PROJECT_FIXTURE])),
    )

    render(<App />)

    expect(
      await screen.findByRole('heading', { level: 1, name: 'Projects' }),
    ).toBeVisible()
    expect(screen.getByRole('combobox', { name: 'Workspace' })).toBeVisible()
    expect(
      screen.getByRole('combobox', { name: 'Product status' }),
    ).toBeVisible()
    expect(screen.getByRole('combobox', { name: 'Stage' })).toBeVisible()
    expect(screen.getByRole('combobox', { name: 'Attention' })).toBeVisible()
    expect(screen.getByRole('searchbox', { name: 'Search' })).toBeVisible()

    const desktopTable = screen.getByRole('table')
    const pmLinks = screen.getAllByRole('link', {
      name: 'Open PM project details',
    })
    expect(pmLinks).not.toHaveLength(0)
    expect(pmLinks[0]).toHaveAttribute('href', '#/projects/personal/pm')
    expect(
      screen.getAllByRole('link', {
        name: 'Open Korion project details',
      }),
    ).not.toHaveLength(0)
    const korionDesktopLink = within(desktopTable).getByRole('link', {
      name: 'Open Korion project details',
    })
    const korionRow = korionDesktopLink.closest('tr')
    expect(korionRow).not.toBeNull()
    expect(
      within(korionRow as HTMLTableRowElement).getByText(
        'Visual vocabulary learning.',
      ),
    ).toBeInTheDocument()
    expect(
      within(korionRow as HTMLTableRowElement).getByText('Available'),
    ).toBeInTheDocument()
    expect(
      within(korionRow as HTMLTableRowElement).getByText('No Active Changes'),
    ).toBeInTheDocument()
    expect(
      within(korionRow as HTMLTableRowElement).queryByText('Not Configured'),
    ).not.toBeInTheDocument()
    expect(screen.getAllByText('8 / 12')).not.toHaveLength(0)
    expect(screen.queryByRole('progressbar')).not.toBeInTheDocument()
    expect(document.body.textContent).not.toContain('%')
  })

  it('renders repository markup as inert text', async () => {
    const productName = '<script>window.__pmInjected = true</script>'
    const summary = '<img src=x onerror="window.__pmInjected = true">'
    const markupProject = makeProject({
      id: 'personal/markup',
      project: 'markup',
      product: { name: productName, summary },
    })
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([markupProject])),
    )

    render(<App />)

    expect(await screen.findAllByText(productName)).not.toHaveLength(0)
    expect(screen.getAllByText(summary)).not.toHaveLength(0)
    const main = screen.getByRole('main')
    expect(main.querySelector('script')).toBeNull()
    expect(main.querySelector('img')).toBeNull()
    expect(main.innerHTML).toContain('&lt;script&gt;')
    expect(main.innerHTML).toContain('&lt;img')
  })

  it('replaces the current history entry while editing project search', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([PROJECT_FIXTURE])),
    )
    const replaceState = vi.spyOn(window.history, 'replaceState')
    const historyLength = window.history.length
    const user = userEvent.setup()

    render(<App />)

    const search = await screen.findByRole('searchbox', { name: 'Search' })
    await user.type(search, 'planning')

    expect(search).toHaveValue('planning')
    expect(window.location.hash).toBe('#/projects?q=planning')
    expect(replaceState).toHaveBeenCalled()
    expect(window.history.length).toBe(historyLength)
  })

  it('hydrates filters and search from the URL for shareable portfolio views', async () => {
    const korion = makeProject({
      id: 'prod/korion',
      workspace: 'prod',
      project: 'korion',
      product: {
        name: 'Korion',
        summary: 'Visual vocabulary learning.',
      },
      planning: { active_changes: [] },
    })
    routeTo(
      '#/projects?workspace=personal&status=active&stage=build&attention=no&q=planning',
    )
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([PROJECT_FIXTURE, korion])),
    )

    render(<App />)

    await screen.findByRole('heading', { level: 1, name: 'Projects' })
    expect(
      within(screen.getByRole('combobox', { name: 'Workspace' })).getByText(
        'personal',
      ),
    ).toBeVisible()
    expect(screen.getByRole('searchbox', { name: 'Search' })).toHaveValue(
      'planning',
    )
    expect(
      screen.getAllByRole('link', { name: 'Open PM project details' }),
    ).not.toHaveLength(0)
    expect(
      screen.queryByRole('link', { name: 'Open Korion project details' }),
    ).not.toBeInTheDocument()
    expect(screen.getByText(/Showing/)).toHaveTextContent(
      'Showing 1 of 2 projects',
    )
  })

  it('renders the requested project detail without a second fetch or aggregate percentage', async () => {
    routeTo('#/projects/personal/pm')
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([PROJECT_FIXTURE])),
    )

    render(<App />)

    expect(
      await screen.findByRole('heading', { level: 1, name: 'PM' }),
    ).toBeVisible()
    for (const heading of [
      'Product brief',
      'Stack and standards',
      'Active changes',
      'Current specs',
      'Archived changes',
    ]) {
      expect(screen.getByRole('heading', { name: heading })).toBeVisible()
    }
    expect(screen.getByText('8 / 12')).toBeVisible()
    expect(screen.getByText('Rust / Axum')).toBeVisible()
    expect(screen.getByText('TypeScript / React / Vite')).toBeVisible()
    expect(screen.getAllByText('docs/product/PRD.md')).not.toHaveLength(0)
    expect(screen.queryByRole('progressbar')).not.toBeInTheDocument()
    expect(document.body.textContent).not.toContain('%')
    expect(fetch).toHaveBeenCalledTimes(1)
  })

  it('opens project details from the keyboard and moves route focus to the detail heading', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([PROJECT_FIXTURE])),
    )
    const user = userEvent.setup()

    render(<App />)
    await screen.findByRole('searchbox', { name: 'Search' })
    const overviewHeading = screen.getByRole('heading', {
      level: 1,
      name: 'Projects',
    })
    await waitFor(() => expect(document.activeElement).toBe(overviewHeading))
    const detailLinks = screen.getAllByRole('link', {
      name: 'Open PM project details',
    })
    const detailLink = detailLinks[detailLinks.length - 1]
    expect(detailLink).toBeVisible()

    detailLink.focus()
    expect(document.activeElement).toBe(detailLink)
    await user.keyboard('{Enter}')

    const detailHeading = await screen.findByRole('heading', {
      level: 1,
      name: 'PM',
    })
    await waitFor(() => expect(document.activeElement).toBe(detailHeading))
    expect(window.location.hash).toBe('#/projects/personal/pm')
    expect(document.title).toBe('pm · PM Projects')
    expect(fetch).toHaveBeenCalledTimes(1)
  })

  it('keeps stale and partial diagnostics visible without hiding healthy project data', async () => {
    const invalidProject = makeProject({
      product: {
        state: 'invalid',
        status: undefined,
        stage: undefined,
      },
      diagnostics: [
        {
          code: 'product.invalid',
          severity: 'error',
          message: 'The product descriptor is invalid.',
        },
      ],
    })
    const snapshot: ProjectPortfolioSnapshot = projectSnapshot(
      [invalidProject],
      {
        stale: true,
        diagnostics: [
          {
            code: 'portfolio.refresh_failed',
            severity: 'warning',
            message: 'The latest portfolio refresh failed.',
          },
        ],
      },
    )
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot))

    render(<App />)

    expect(await screen.findByText('Stale portfolio snapshot.')).toBeVisible()
    expect(screen.getByText('portfolio.refresh_failed')).toBeVisible()
    expect(screen.getAllByText('Invalid')).not.toHaveLength(0)
    expect(
      screen.getAllByRole('link', { name: 'Open PM project details' }),
    ).not.toHaveLength(0)
  })

  it('shows distinct empty and request-error states', async () => {
    vi.mocked(fetch).mockResolvedValueOnce(jsonResponse(projectSnapshot([])))

    const first = render(<App />)
    expect(await screen.findByText('No managed projects')).toBeVisible()
    first.unmount()

    vi.mocked(fetch).mockResolvedValueOnce({
      ok: false,
      status: 503,
    } as Response)
    render(<App />)

    expect(await screen.findByText('Project portfolio unavailable')).toBeVisible()
    expect(screen.getByText('Projects request failed (503).')).toBeVisible()
    expect(screen.getByRole('button', { name: 'Try again' })).toBeVisible()
  })

  it('polls at 30 seconds, pauses updates, and still allows manual refresh', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([PROJECT_FIXTURE])),
    )
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime })

    render(<App />)
    await screen.findByRole('heading', { level: 1, name: 'Projects' })

    await user.click(screen.getByRole('button', { name: 'Pause' }))
    await act(async () => {
      vi.advanceTimersByTime(30_000)
    })
    expect(fetch).toHaveBeenCalledTimes(1)

    await user.click(screen.getByRole('button', { name: 'Refresh' }))
    await waitFor(() => expect(fetch).toHaveBeenCalledTimes(2))
    expect(vi.mocked(fetch).mock.calls[1][1]).toMatchObject({
      headers: {
        accept: 'application/json',
        'cache-control': 'no-cache',
      },
    })

    const resume = screen.getByRole('button', { name: 'Resume' })
    await user.click(resume)
    await act(async () => {
      vi.advanceTimersByTime(30_000)
    })
    expect(fetch).toHaveBeenCalledTimes(2)

    act(() => resume.blur())
    await act(async () => {
      vi.advanceTimersByTime(30_000)
    })
    await waitFor(() => expect(fetch).toHaveBeenCalledTimes(3))
  })

  it('does not poll while the document is hidden', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    const visibility = vi
      .spyOn(document, 'visibilityState', 'get')
      .mockReturnValue('visible')
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(projectSnapshot([PROJECT_FIXTURE])),
    )

    render(<App />)
    await screen.findByRole('searchbox', { name: 'Search' })

    visibility.mockReturnValue('hidden')
    act(() => document.dispatchEvent(new Event('visibilitychange')))
    await act(async () => {
      vi.advanceTimersByTime(60_000)
    })
    expect(fetch).toHaveBeenCalledTimes(1)

    visibility.mockReturnValue('visible')
    act(() => document.dispatchEvent(new Event('visibilitychange')))
    await act(async () => {
      vi.advanceTimersByTime(30_000)
    })
    await waitFor(() => expect(fetch).toHaveBeenCalledTimes(2))
  })

  it('coalesces manual refresh with an in-flight portfolio request', async () => {
    let resolveRequest:
      | ((response: Response | PromiseLike<Response>) => void)
      | undefined
    const request = new Promise<Response>((resolve) => {
      resolveRequest = resolve
    })
    vi.mocked(fetch).mockReturnValue(request)
    const user = userEvent.setup()

    render(<App />)
    await user.click(screen.getByRole('button', { name: 'Refresh' }))
    expect(fetch).toHaveBeenCalledTimes(1)

    resolveRequest?.(jsonResponse(projectSnapshot([PROJECT_FIXTURE])))
    expect(
      await screen.findByRole('heading', { level: 1, name: 'Projects' }),
    ).toBeVisible()
  })

  it('switches between Projects and Processes without mixing their APIs', async () => {
    const processSnapshot = {
      schema_version: 1,
      apps: [],
      background_count: 0,
      foreground_count: 0,
      attention_count: 0,
    }
    vi.mocked(fetch).mockImplementation(async (input) => {
      if (String(input) === '/api/projects') {
        return jsonResponse(projectSnapshot([PROJECT_FIXTURE]))
      }
      if (String(input) === '/api/dashboard') {
        return jsonResponse(processSnapshot)
      }
      return { ok: false, status: 404 } as Response
    })
    const user = userEvent.setup()

    render(<App />)
    await screen.findByRole('heading', { level: 1, name: 'Projects' })

    await user.click(screen.getByRole('link', { name: 'Processes' }))
    expect(
      await screen.findByText('No PM processes are running'),
    ).toBeVisible()
    expect(screen.getByRole('link', { name: 'Processes' })).toHaveAttribute(
      'aria-current',
      'page',
    )

    await user.click(screen.getByRole('link', { name: 'Projects' }))
    expect(
      await screen.findByRole('heading', { level: 1, name: 'Projects' }),
    ).toBeVisible()
    expect(screen.getByRole('link', { name: 'Projects' })).toHaveAttribute(
      'aria-current',
      'page',
    )

    expect(vi.mocked(fetch).mock.calls.map(([input]) => String(input))).toEqual([
      '/api/projects',
      '/api/dashboard',
      '/api/projects',
    ])
  })
})
