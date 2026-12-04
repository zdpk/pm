import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import App from '@/App'
import {
  appIdentity,
  detectViewer,
  getFrontendPresentation,
  type DashboardApp,
  type DashboardSnapshot,
} from '@/dashboard'
import { ProcessesView } from '@/processes-view'

const RUNNING_FRONTEND: DashboardApp = {
  workspace: 'personal',
  project: 'social-manager',
  service: 'front',
  kind: 'frontend',
  mode: 'background',
  pid: 78643,
  upstream_port: 17790,
  started_at: '2026-07-27 12:17:33 UTC',
  url: 'http://front.social-manager.personal.localhost:7100/',
  meshnet_urls: ['http://m5-air.nord:17790/'],
  error: null,
  status: 'running',
  state: 'running',
}

const RUNNING_BACKEND: DashboardApp = {
  ...RUNNING_FRONTEND,
  project: 'backend-only',
  service: 'api',
  kind: 'backend',
  upstream_port: 17791,
  url: null,
  meshnet_urls: [],
}

/** Declared in ports.json, never run: no PID, no start time, no mode. */
const NEVER_STARTED_FRONTEND: DashboardApp = {
  workspace: 'personal',
  project: 'paper',
  service: 'front',
  kind: 'frontend',
  mode: null,
  pid: null,
  upstream_port: 18801,
  started_at: null,
  url: null,
  meshnet_urls: [],
  error: null,
  status: 'not_started',
  state: 'never_started',
}

function snapshot(
  apps: DashboardApp[],
  overrides: Partial<DashboardSnapshot> = {},
): DashboardSnapshot {
  return {
    schema_version: 3,
    apps,
    background_count: apps.filter((app) => app.mode === 'background').length,
    foreground_count: apps.filter((app) => app.mode === 'foreground').length,
    attention_count: apps.filter(
      (app) => app.status !== 'running' && app.status !== 'not_started',
    ).length,
    degraded: false,
    lifecycle_controls: false,
    ...overrides,
  }
}

function jsonResponse(data: DashboardSnapshot): Response {
  return {
    ok: true,
    json: async () => data,
  } as Response
}

describe('PM dashboard', () => {
  beforeEach(() => {
    window.location.hash = '#/processes'
    vi.stubGlobal('fetch', vi.fn())
  })

  afterEach(() => {
    cleanup()
    vi.useRealTimers()
    vi.unstubAllGlobals()
  })

  it('keeps one card identity when pid and port change', () => {
    expect(
      appIdentity({
        ...RUNNING_FRONTEND,
        pid: 1,
        upstream_port: 17239,
      }),
    ).toBe(
      appIdentity({
        ...RUNNING_FRONTEND,
        pid: 2,
        upstream_port: 14919,
      }),
    )
    expect(appIdentity(RUNNING_FRONTEND)).toBe(
      'personal/social-manager/front',
    )
  })

  it('shows aster skeletons during the initial request', () => {
    vi.mocked(fetch).mockReturnValue(new Promise(() => {}))

    render(<App />)

    expect(screen.getByLabelText('Dashboard loading')).toHaveAttribute(
      'aria-busy',
      'true',
    )
    expect(document.querySelectorAll('.as-skeleton')).not.toHaveLength(0)
  })

  it('groups apps by workspace and sorts running apps within each group', async () => {
    const apps: DashboardApp[] = [
      { ...NEVER_STARTED_FRONTEND, project: 'same-name', workspace: 'prod' },
      { ...RUNNING_FRONTEND, workspace: 'prod', project: 'korion' },
      { ...NEVER_STARTED_FRONTEND, project: 'same-name', workspace: 'personal' },
      RUNNING_FRONTEND,
      { ...RUNNING_BACKEND, workspace: 'backend-only' },
    ]
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot(apps)))
    render(<App />)
    const personal = await screen.findByRole('region', { name: 'personal' })
    const prod = screen.getByRole('region', { name: 'prod' })
    expect(screen.queryByRole('region', { name: 'backend-only' })).toBeNull()
    expect(within(personal).getByText('2 apps')).toBeVisible()
    expect(within(prod).getByText('2 apps')).toBeVisible()
    expect(within(personal).getAllByRole('heading', { level: 4 }).map(h => h.textContent))
      .toEqual(['Social Manager', 'same-name'])
    expect(within(prod).getAllByRole('heading', { level: 4 }).map(h => h.textContent))
      .toEqual(['Korion Web', 'same-name'])
    expect(screen.getAllByRole('heading', { level: 3 }).map(h => h.textContent))
      .toEqual(['personal', 'prod'])
  })

  it('uses the local route when the dashboard is opened locally', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([RUNNING_FRONTEND])))

    render(<App />)

    const cardLink = await screen.findByRole('link', {
      name: 'Open Social Manager via Local',
    })
    expect(cardLink).toHaveAttribute(
      'href',
      'http://front.social-manager.personal.localhost:7100/',
    )
    expect(cardLink).not.toHaveAttribute(
      'href',
      'http://m5-air.nord:17790/',
    )
    expect(within(cardLink).getByText('Running')).toBeVisible()
    expect(cardLink).not.toHaveAttribute('title')
  })

  it('keeps application tiles compact and exposes details on hover and focus', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([RUNNING_FRONTEND])))
    const user = userEvent.setup()

    render(<App />)

    const cardLink = await screen.findByRole('link', {
      name: 'Open Social Manager via Local',
    })
    vi.stubGlobal('innerWidth', 390)
    vi.stubGlobal('innerHeight', 844)
    const cardRect = new DOMRect(16, 165, 98.5, 138.5)
    const rectSpy = vi
      .spyOn(cardLink, 'getBoundingClientRect')
      .mockReturnValue(cardRect)
    expect(within(cardLink).getByText('Social Manager')).toBeVisible()
    expect(within(cardLink).getByText('Running')).toBeVisible()
    expect(cardLink.querySelector('img')).toHaveAttribute(
      'src',
      '/api/favicon/personal/social-manager/front',
    )
    expect(
      within(cardLink).queryByText('personal/social-manager/front'),
    ).toBeNull()
    expect(
      within(cardLink).queryByText(/Multi-brand publishing operations/),
    ).toBeNull()
    expect(within(cardLink).queryByText(/17790/)).toBeNull()
    expect(within(cardLink).queryByText(/78643/)).toBeNull()
    expect(
      within(cardLink).queryByText('2026-07-27 12:17:33 UTC'),
    ).toBeNull()
    expect(within(cardLink).queryByText('Background')).toBeNull()

    await user.hover(cardLink)
    const hoverTooltip = await screen.findByRole('tooltip')
    expect(cardLink).toHaveAttribute('aria-describedby', hoverTooltip.id)
    expect(hoverTooltip).toHaveTextContent('personal/social-manager/front')
    expect(hoverTooltip).toHaveTextContent(
      'Multi-brand publishing operations, account health and delivery queues across connected social channels.',
    )
    expect(hoverTooltip).toHaveTextContent(/Status\s*Running/)
    expect(hoverTooltip).toHaveTextContent(/Access\s*Local/)
    expect(hoverTooltip).not.toHaveTextContent(/17790|78643|2026-07-27/)
    expect(hoverTooltip).not.toHaveTextContent('Background')
    expect(Number.parseFloat(hoverTooltip.style.top)).toBeGreaterThanOrEqual(
      cardRect.bottom + 8,
    )

    await user.unhover(cardLink)
    await waitFor(() =>
      expect(screen.queryByRole('tooltip')).not.toBeInTheDocument(),
    )
    rectSpy.mockRestore()

    act(() => cardLink.focus())
    expect(cardLink).toHaveFocus()
    const focusTooltip = await screen.findByRole('tooltip')
    expect(cardLink).toHaveAttribute('aria-describedby', focusTooltip.id)
    expect(focusTooltip).toHaveTextContent('personal/social-manager/front')

    act(() => cardLink.blur())
    await waitFor(() =>
      expect(screen.queryByRole('tooltip')).not.toBeInTheDocument(),
    )
  })

  it('falls back to initials when a site has no favicon', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([RUNNING_FRONTEND])))
    render(<App />)
    const card = await screen.findByRole('link', { name: 'Open Social Manager via Local' })
    fireEvent.error(card.querySelector('img')!)
    expect(card.querySelector('img')).toBeNull()
    expect(within(card).getByText('SM')).toBeVisible()
    expect(within(card).getByText('Social Manager')).toBeVisible()
  })

  it('uses service favicon URLs and retains frontend descriptions', () => {
    const presentations = [
      [
        'personal',
        'i-learn',
        'front',
        'i-learn',
        '/api/favicon/personal/i-learn/front',
        'Cloud certification roadmaps, practice, AI tutoring and readiness.',
      ],
      [
        'personal',
        'social-manager',
        'front',
        'Social Manager',
        '/api/favicon/personal/social-manager/front',
        'Multi-brand publishing operations, account health and delivery queues across connected social channels.',
      ],
      [
        'personal',
        'stock-analyzer',
        'front',
        'stock-analyzer',
        '/api/favicon/personal/stock-analyzer/front',
        'Evidence-backed futures flow and bio-pharma research.',
      ],
      [
        'prod',
        'korion',
        'front',
        'Korion Web',
        '/api/favicon/prod/korion/front',
        'Visual vocabulary learning across Korean, Japanese and English.',
      ],
      [
        'prod',
        'korion',
        'studio',
        'Korion Studio',
        '/api/favicon/prod/korion/studio',
        'A private content studio for characters, word art, storybooks and social publishing.',
      ],
      [
        'prod',
        'topclass',
        'front',
        'topclass',
        '/api/favicon/prod/topclass/front',
        'Global rankings remixed into editorial cards and short-form stories.',
      ],
    ] as const

    for (
      const [
        workspace,
        project,
        service,
        displayName,
        faviconPath,
        description,
      ] of presentations
    ) {
      expect(
        getFrontendPresentation({
          ...RUNNING_FRONTEND,
          workspace,
          project,
          service,
        }),
      ).toEqual({ displayName, faviconPath, description })
    }
  })

  it('distinguishes Korion screens and keeps pending or failed runs non-navigable', async () => {
    const apps = [
      { service: 'front', status: 'stopped', state: 'stopped' },
      { service: 'storybook', status: 'running', state: 'running' },
      { service: 'wireframe', status: 'starting', state: 'starting' },
      { service: 'simulator', status: 'failed', state: 'failed' },
    ].map((entry) => ({ ...RUNNING_FRONTEND, workspace: 'prod', project: 'korion', ...entry })) as DashboardApp[]
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot(apps)))
    render(<App />)
    expect(await screen.findByRole('heading', { name: 'Korion Storybook' })).toBeVisible()
    for (const name of ['Korion Web', 'Korion Wireframe', 'Korion Simulator']) {
      const heading = screen.getByRole('heading', { name })
      expect(heading).toBeVisible()
      expect(heading.closest('a')).toBeNull()
    }
    expect(screen.getByText('Starting')).toBeVisible()
    expect(screen.getByText('Needs attention')).toBeVisible()
  })

  it('renders stopped frontends as non-links', async () => {
    const stopped = {
      ...RUNNING_FRONTEND,
      project: 'i-learn',
      pid: 18841,
      // Not published either; a stopped app with a mapping reports it.
      meshnet_urls: [],
      status: 'stale' as const,
      state: 'stopped' as const,
    }
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([stopped])))

    render(<App />)

    const card = await screen.findByRole('article', {
      name: 'i-learn is unavailable',
    })
    expect(card.closest('a')).toBeNull()
    expect(within(card).getByText('Stopped')).toBeVisible()
    expect(card).toHaveAttribute('tabindex', '0')
    // is-unavailable is what makes the missing click target visible; without it
    // the card is a live card that silently swallows the click.
    expect(card).toHaveClass('is-unavailable')

    act(() => card.focus())
    const tooltip = await screen.findByRole('tooltip')
    expect(card).toHaveAttribute('aria-describedby', tooltip.id)
    expect(tooltip).toHaveTextContent('personal/i-learn/front')
    expect(tooltip).toHaveTextContent(/Status\s*Stopped/)
    expect(tooltip).toHaveTextContent(/Access\s*Unavailable/)
    expect(tooltip).not.toHaveTextContent(/17790|18841|2026-07-27/)
  })

  it('orders running frontends before inactive ones', async () => {
    const stopped = {
      ...RUNNING_FRONTEND,
      project: 'i-learn',
      status: 'stale' as const,
      state: 'stopped' as const,
    }
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(
        snapshot([stopped, NEVER_STARTED_FRONTEND, RUNNING_FRONTEND]),
      ),
    )

    render(<App />)

    await screen.findByRole('link', {
      name: 'Open Social Manager via Local',
    })
    expect(
      [...document.querySelectorAll('.pm-apps .pm-app__title')].map(
        (title) => title.textContent,
      ),
    ).toEqual(['Social Manager', 'i-learn', 'paper'])
  })

  it('renders a declared service that never ran, apart from a stopped one', async () => {
    const stopped = {
      ...RUNNING_FRONTEND,
      project: 'i-learn',
      pid: 18841,
      status: 'stale' as const,
      state: 'stopped' as const,
    }
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([stopped, NEVER_STARTED_FRONTEND])),
    )

    render(<App />)

    const neverStarted = await screen.findByRole('article', {
      name: 'paper is unavailable',
    })
    expect(neverStarted.closest('a')).toBeNull()
    // Wording, not tone, is what separates the two non-running states.
    expect(within(neverStarted).getByText('Not started')).toBeVisible()
    expect(within(neverStarted).queryByText(/18801/)).toBeNull()
    expect(neverStarted).toHaveAttribute('tabindex', '0')

    act(() => neverStarted.focus())
    const neverStartedTooltip = await screen.findByRole('tooltip')
    expect(neverStartedTooltip).toHaveTextContent('personal/paper/front')
    expect(neverStartedTooltip).toHaveTextContent(/Status\s*Not started/)
    expect(neverStartedTooltip).toHaveTextContent(/Access\s*Unavailable/)
    expect(neverStartedTooltip).not.toHaveTextContent('18801')

    act(() => neverStarted.blur())
    await waitFor(() =>
      expect(screen.queryByRole('tooltip')).not.toBeInTheDocument(),
    )

    const stoppedCard = screen.getByRole('article', {
      name: 'i-learn is unavailable',
    })
    expect(within(stoppedCard).getByText('Stopped')).toBeVisible()
  })

  it('omits backend processes from the application grid and summary', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([RUNNING_FRONTEND, RUNNING_BACKEND])),
    )

    render(<App />)

    await screen.findByRole('link', {
      name: 'Open Social Manager via Local',
    })
    expect(
      screen.queryByRole('heading', { name: 'Backend & other processes' }),
    ).not.toBeInTheDocument()
    expect(screen.queryByText('personal / backend-only / api')).toBeNull()

    const summary = screen.getByLabelText('Applications summary')
    expect(
      within(summary).getByText('apps').closest('.pm-metric'),
    ).toHaveTextContent(/1\s*apps/)
    expect(
      within(summary).getByText('available').closest('.pm-metric'),
    ).toHaveTextContent(/1\s*available/)
    expect(
      within(summary).getByText('need attention').closest('.pm-metric'),
    ).toHaveTextContent(/0\s*need attention/)
  })

  it('uses the applications empty state for a backend-only snapshot', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([RUNNING_BACKEND])))

    render(<App />)

    expect(await screen.findByText('No applications')).toBeVisible()
    expect(
      screen.getByText('PM is not currently managing a frontend application.'),
    ).toBeVisible()
    expect(screen.queryByText('personal / backend-only / api')).toBeNull()

    const summary = screen.getByLabelText('Applications summary')
    expect(
      within(summary).getByText('apps').closest('.pm-metric'),
    ).toHaveTextContent(/0\s*apps/)
    expect(
      within(summary).getByText('available').closest('.pm-metric'),
    ).toHaveTextContent(/0\s*available/)
  })

  it('does not count a never-started service as needing attention', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([RUNNING_FRONTEND, NEVER_STARTED_FRONTEND])),
    )

    render(<App />)

    await screen.findByRole('article', { name: 'paper is unavailable' })
    const summary = screen.getByLabelText('Applications summary')
    const attention = within(summary)
      .getByText('need attention')
      .closest('.pm-metric')
    expect(attention).toHaveTextContent(/0\s*need attention/)
  })

  it('says so when the application inventory is incomplete', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([RUNNING_FRONTEND], { degraded: true })),
    )

    render(<App />)

    expect(
      await screen.findByText(
        'Application inventory is incomplete, so only currently running applications are listed.',
      ),
    ).toBeVisible()
  })

  it('shows a route warning separately from the running state', async () => {
    const routeMissing = {
      ...RUNNING_FRONTEND,
      status: 'route_missing' as const,
      url: null,
      meshnet_urls: [],
    }
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([routeMissing], { attention_count: 1 })),
    )

    render(<App />)

    const card = await screen.findByRole('article', {
      name: 'Social Manager is unavailable',
    })
    expect(within(card).getByText('Needs attention')).toBeVisible()
    expect(within(card).queryByText('Running')).toBeNull()
    expect(within(card).queryByText('Route missing')).toBeNull()

    act(() => card.focus())
    const tooltip = await screen.findByRole('tooltip')
    expect(tooltip).toHaveTextContent(/Status\s*Running · Route missing/)
    expect(tooltip).toHaveTextContent(/Access\s*Unavailable/)
  })

  it('pauses automatic updates and supports a manual refresh', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([RUNNING_FRONTEND])))
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime })

    render(<App />)
    await screen.findByRole('link', {
      name: 'Open Social Manager via Local',
    })

    await user.click(screen.getByRole('button', { name: 'Pause' }))
    expect(screen.getByRole('button', { name: 'Resume' })).toHaveAttribute(
      'aria-pressed',
      'true',
    )

    await act(async () => {
      vi.advanceTimersByTime(5_000)
    })
    expect(fetch).toHaveBeenCalledTimes(1)

    await user.click(screen.getByRole('button', { name: 'Refresh' }))
    await waitFor(() => expect(fetch).toHaveBeenCalledTimes(2))

    const resume = screen.getByRole('button', { name: 'Resume' })
    await user.click(resume)
    expect(resume).toHaveAttribute('aria-pressed', 'false')

    await act(async () => {
      vi.advanceTimersByTime(5_000)
    })
    expect(fetch).toHaveBeenCalledTimes(2)

    act(() => resume.blur())
    await act(async () => {
      vi.advanceTimersByTime(5_000)
    })
    await waitFor(() => expect(fetch).toHaveBeenCalledTimes(3))
  })

  it('uses the aster empty state for empty and error responses', async () => {
    vi.mocked(fetch).mockResolvedValueOnce(jsonResponse(snapshot([])))

    const { unmount } = render(<App />)
    expect(await screen.findByText('No applications')).toBeVisible()
    expect(
      screen.getByText('PM is not currently managing a frontend application.'),
    ).toBeVisible()
    unmount()

    vi.mocked(fetch).mockResolvedValueOnce({
      ok: false,
      status: 503,
    } as Response)
    render(<App />)

    expect(await screen.findByText('Dashboard unavailable')).toBeVisible()
    expect(screen.getByText('Dashboard request failed (503).')).toBeVisible()
    expect(screen.getByRole('button', { name: 'Try again' })).toBeVisible()
  })
})

describe('viewer-aware links', () => {
  beforeEach(() => {
    window.location.hash = '#/processes'
    vi.stubGlobal('fetch', vi.fn())
  })

  afterEach(() => {
    cleanup()
    vi.unstubAllGlobals()
  })

  it('treats *.localhost, localhost and loopback as the local viewer', () => {
    expect(detectViewer('pm.localhost')).toBe('local')
    expect(detectViewer('localhost')).toBe('local')
    expect(detectViewer('127.0.0.1')).toBe('local')
    expect(detectViewer('front.web.personal.localhost')).toBe('local')
    expect(detectViewer('m5-air.nord')).toBe('meshnet')
    expect(detectViewer('100.117.230.112')).toBe('meshnet')
  })

  it('does not hand a remote viewer a *.localhost link', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([{ ...RUNNING_FRONTEND, meshnet_urls: [] }])),
    )
    const user = userEvent.setup()

    render(<ProcessesView viewer="meshnet" />)

    const card = await screen.findByRole('article', {
      name: 'Social Manager is unavailable',
    })
    expect(screen.queryByRole('link', { name: /Open Social Manager/ })).toBeNull()
    expect(within(card).getByText('Running')).toBeVisible()

    await user.hover(card)
    const tooltip = await screen.findByRole('tooltip')
    expect(tooltip).toHaveTextContent('No Meshnet address')
    expect(tooltip).toHaveTextContent(
      'pm proxy status',
    )
  })

  it('still links the local route for the local viewer', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([{ ...RUNNING_FRONTEND, meshnet_urls: [] }])),
    )

    render(<ProcessesView viewer="local" />)

    const cardLink = await screen.findByRole('link', {
      name: 'Open Social Manager via Local',
    })
    expect(cardLink).toHaveAttribute(
      'href',
      'http://front.social-manager.personal.localhost:7100/',
    )
  })

  it('links the meshnet address for a remote viewer', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([RUNNING_FRONTEND])))

    render(<ProcessesView viewer="meshnet" />)

    const cardLink = await screen.findByRole('link', {
      name: 'Open Social Manager via Meshnet',
    })
    expect(cardLink).toHaveAttribute(
      'href',
      'http://m5-air.nord:17790/',
    )
  })

  it('keeps stopped frontends unavailable', async () => {
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(
        snapshot([
          { ...RUNNING_FRONTEND, url: null, status: 'stopped', state: 'stopped' },
        ]),
      ),
    )
    const user = userEvent.setup()

    render(<ProcessesView viewer="meshnet" />)

    const card = await screen.findByRole('article', {
      name: 'Social Manager is unavailable',
    })
    expect(screen.queryByRole('link', { name: /Open Social Manager/ })).toBeNull()

    await user.hover(card)
    const tooltip = await screen.findByRole('tooltip')
    expect(tooltip).toHaveTextContent(/Access\s*Unavailable/)
    expect(tooltip).not.toHaveTextContent('http://m5-air.nord:17790/')
  })
})

describe('lifecycle controls', () => {
  beforeEach(() => {
    window.location.hash = '#/processes'
    vi.stubGlobal('fetch', vi.fn())
  })

  afterEach(() => {
    cleanup()
    vi.unstubAllGlobals()
  })

  it('offers no actions unless the daemon enables them', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse(snapshot([RUNNING_FRONTEND])))

    render(<App />)

    await screen.findByRole('link', { name: 'Open Social Manager via Local' })
    expect(screen.queryByRole('button', { name: 'Actions for Social Manager' })).toBeNull()
  })

  it('stops a running service from the card menu and refreshes', async () => {
    const enabled = snapshot([RUNNING_FRONTEND], { lifecycle_controls: true })
    vi.mocked(fetch).mockResolvedValue(jsonResponse(enabled))
    const user = userEvent.setup()

    render(<App />)

    const actions = await screen.findByRole('button', { name: 'Actions for Social Manager' })
    await user.click(actions)
    const menu = screen.getByRole('menu')
    expect(within(menu).getByRole('menuitem', { name: 'Stop front' })).toBeEnabled()
    expect(within(menu).queryByRole('menuitem', { name: 'Run front' })).toBeNull()

    await user.click(within(menu).getByRole('menuitem', { name: 'Stop front' }))

    const lifecycleCall = vi
      .mocked(fetch)
      .mock.calls.find(([url]) => url === '/api/lifecycle')
    expect(lifecycleCall).toBeDefined()
    const init = lifecycleCall![1] as RequestInit
    expect(init.method).toBe('POST')
    expect(init.headers).toMatchObject({
      'content-type': 'application/json',
      'x-pm-dashboard': 'lifecycle',
    })
    expect(JSON.parse(String(init.body))).toEqual({
      workspace: 'personal',
      project: 'social-manager',
      service: 'front',
      action: 'stop',
    })
    expect(screen.queryByRole('menu')).toBeNull()
    await waitFor(() =>
      expect(
        vi.mocked(fetch).mock.calls.filter(([url]) => url === '/api/dashboard').length,
      ).toBeGreaterThanOrEqual(2),
    )
  })

  it('runs every service of the project', async () => {
    const stopped = { ...RUNNING_FRONTEND, url: null, status: 'stopped' as const, state: 'stopped' as const }
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([stopped], { lifecycle_controls: true })),
    )
    const user = userEvent.setup()

    render(<App />)

    await user.click(await screen.findByRole('button', { name: 'Actions for Social Manager' }))
    const menu = screen.getByRole('menu')
    expect(within(menu).getByRole('menuitem', { name: 'Run front' })).toBeEnabled()
    await user.click(within(menu).getByRole('menuitem', { name: 'Run all of social-manager' }))

    const [, init] = vi
      .mocked(fetch)
      .mock.calls.find(([url]) => url === '/api/lifecycle')!
    expect(JSON.parse(String((init as RequestInit).body))).toEqual({
      workspace: 'personal',
      project: 'social-manager',
      service: null,
      action: 'run',
    })
  })

  it('shows the daemon\'s refusal and keeps the card', async () => {
    const enabled = snapshot([RUNNING_FRONTEND], { lifecycle_controls: true })
    vi.mocked(fetch).mockImplementation(async (url) =>
      url === '/api/lifecycle'
        ? ({
            ok: false,
            status: 403,
            text: async () => 'Lifecycle requests must be same-origin\n',
          } as Response)
        : jsonResponse(enabled),
    )
    const user = userEvent.setup()

    render(<App />)

    await user.click(await screen.findByRole('button', { name: 'Actions for Social Manager' }))
    await user.click(screen.getByRole('menuitem', { name: 'Stop front' }))

    const alert = await screen.findByRole('alert')
    expect(alert).toHaveTextContent('Lifecycle requests must be same-origin')
    expect(screen.getByRole('link', { name: 'Open Social Manager via Local' })).toBeVisible()
  })

  it('marks a transitioning app busy and surfaces its error', async () => {
    const failing = {
      ...RUNNING_FRONTEND,
      url: null,
      error: 'service exited before readiness',
      status: 'failed' as const,
      state: 'failed' as const,
    }
    const starting = { ...RUNNING_FRONTEND, url: null, status: 'starting' as const, state: 'starting' as const }
    vi.mocked(fetch).mockResolvedValue(
      jsonResponse(snapshot([starting, { ...failing, project: 'paper' }], { lifecycle_controls: true })),
    )
    const user = userEvent.setup()

    render(<App />)

    await user.click(await screen.findByRole('button', { name: 'Actions for Social Manager' }))
    expect(screen.getByRole('menuitem', { name: 'Run front' })).toBeDisabled()
    await user.keyboard('{Escape}')
    expect(screen.queryByRole('menu')).toBeNull()

    const failed = screen.getByRole('article', { name: 'paper is unavailable' })
    act(() => failed.focus())
    const tooltip = await screen.findByRole('tooltip')
    expect(tooltip).toHaveTextContent(/Error\s*service exited before readiness/)
  })
})
