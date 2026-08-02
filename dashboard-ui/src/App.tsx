import { useEffect, useState } from 'react'

import {
  parseDashboardRoute,
  routeDocumentTitle,
  type DashboardRoute,
} from '@/dashboard-route'
import { ProcessesView } from '@/processes-view'
import { ProjectsView } from '@/projects-view'

function RouteNotFound({
  route,
}: {
  route: Extract<DashboardRoute, { kind: 'not_found' }>
}) {
  return (
    <main className="pm-notfound">
      <div className="pm-notfound__card">
        <p className="pm-notfound__eyebrow">PM dashboard</p>
        <h1 id="page-title" tabIndex={-1}>
          View not found
        </h1>
        <p className="as-muted">
          The dashboard route <code>{route.requested}</code> does not exist.
        </p>
        <div className="pm-notfound__actions">
          <a className="as-btn as-btn--secondary" href="#/processes">
            Processes
          </a>
          <a className="as-btn as-btn--primary" href="#/projects">
            Projects
          </a>
        </div>
      </div>
    </main>
  )
}

function currentRoute(): DashboardRoute {
  return parseDashboardRoute(window.location.hash)
}

function App() {
  const [route, setRoute] = useState<DashboardRoute>(currentRoute)
  const routeTitle = routeDocumentTitle(route)

  useEffect(() => {
    const updateRoute = () => setRoute(currentRoute())
    window.addEventListener('hashchange', updateRoute)
    return () => window.removeEventListener('hashchange', updateRoute)
  }, [])

  useEffect(() => {
    document.title = routeTitle
    const timer = window.setTimeout(() => {
      document.getElementById('page-title')?.focus({ preventScroll: true })
    })
    return () => window.clearTimeout(timer)
  }, [route.key, routeTitle])

  if (route.kind === 'projects' || route.kind === 'project') {
    return <ProjectsView route={route} />
  }
  if (route.kind === 'not_found') {
    return <RouteNotFound route={route} />
  }
  return <ProcessesView />
}

export default App
