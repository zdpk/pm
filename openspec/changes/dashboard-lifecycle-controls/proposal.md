## Why

The dashboard shows what is running and where to reach it, and stops there.
Starting or stopping a service means leaving the browser for a terminal on the
machine that runs PM — which, when the dashboard is being viewed from another
device over the tailnet, is not the device in hand. The one surface that works
from anywhere cannot act.

The read-only rule was deliberate: the dashboard is served by an HTTP proxy,
`*.localhost` resolves to loopback for every site a browser visits, and once
published through Tailscale Serve the page is reachable by every device on the
tailnet. A write endpoint on that surface needs a gate the user opens on
purpose and a request shape that a page on another origin cannot forge.

## What Changes

- `config.json` gains `dev.dashboard_lifecycle_controls`, default `false`.
- With it on, `GET /api/dashboard` SHALL carry `lifecycle_controls: true` and
  each app SHALL carry its failure reason as `error` when its status is failed.
  Both fields are omitted otherwise; `schema_version` stays 2.
- The daemon SHALL accept `POST /api/lifecycle` on dashboard hosts with a JSON
  body naming a workspace, project, optional service, and `run` or `stop`. It
  SHALL refuse the request with 403 unless it carries `Content-Type:
  application/json`, the header `x-pm-dashboard: lifecycle`, and — when the
  browser sends one — an `Origin` whose hostname is the request's own host and
  a `Sec-Fetch-Site` of `same-origin` or `none`. It SHALL answer 404 while the
  setting is off or the target is unknown, and 202 once the request has been
  handed to the lifecycle socket `pm run` and `pm stop` use.
- The client SHALL show an actions button on every frontend card when the
  snapshot enables it, with *Run* or *Stop* for the service and *Run all* /
  *Stop all* for the project. It SHALL refresh the snapshot immediately after a
  202, show a refusal inline, and show a failed app's reason in its tooltip.

## Trust boundary

Reaching the dashboard host at all is the grant: on loopback, being the local
user; over Serve, being a device on the tailnet. This change does not widen who
can reach the page. It refuses to let a page from another origin use that reach
through the browser, which the read-only dashboard never had to consider. The
setting exists so the wider grant is chosen, not inherited.

## Non-Goals

- No authentication of its own; the tailnet ACL and loopback are the perimeter.
- No restart, no log access, no environment values.
- No synchronous outcome. The snapshot's ledger-derived statuses already report
  transitions and failures; the endpoint reuses them rather than holding a
  request open for a minute-long start.

## Affected capabilities

- `local-dev-orchestrator` — dashboard write endpoint and card controls.
