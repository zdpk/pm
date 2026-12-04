> Superseded by [meshnet-remote-access](../meshnet-remote-access/proposal.md). This proposal records the earlier Tailscale design.

## Why

Opening the dashboard from another machine on the tailnet and clicking an app
fails with `No pm route for hostname 'web.ecotable.prod.localhost'`. The message
does not come from the machine running the app. It comes from the viewer's own
PM daemon: the card linked to a `*.localhost` route, the viewer's browser
resolved it to the viewer's loopback, and the viewer's daemon had no such route.

Three things combine to make this the normal outcome rather than an edge case.

1. **The dashboard hands out machine-local links to remote viewers.** A frontend
   card prefers its Tailnet address and otherwise links the `*.localhost` route,
   regardless of where the page is being viewed from. Stopped apps drop their
   Tailnet address entirely, so a remote viewer cannot tell "stopped" from
   "never published".
2. **Tailnet reachability is opt-in per service and manual.** A frontend is
   reachable from another machine only when a Tailscale Serve handler proxies
   its port. `pm tailscale serve` creates one, but nothing does so on `pm run`,
   so newly started frontends are local-only until someone remembers.
3. **Next.js dev servers block the hosts PM reaches them from.** Every PM route
   and every Tailnet address is a cross-origin request to a Next dev server.
   Next 16 answers 403 to HMR and dev assets from any host not in
   `allowedDevOrigins`; the projects on hand list one of the two hosts, or
   neither, so a page reached the right way still breaks.

## What Changes

- **Viewer-aware dashboard links.** The dashboard client SHALL classify its own
  hostname as local (`localhost`, loopback, any `*.localhost`) or remote. A
  remote viewer SHALL never be linked to a `*.localhost` route; a running
  frontend without a Tailnet address SHALL render as unavailable with the
  `pm tailscale serve` command in its tooltip. The read model SHALL report a
  service's Tailnet addresses whenever Serve proxies its port, running or not;
  the client SHALL link them only while running and SHALL show a stopped app's
  address in its tooltip.
- **Automatic publishing.** A new `dev.tailscale_auto_serve` setting, default
  `false`. When set, `pm run` SHALL publish every frontend it reports ready
  through the same port rule as `pm tailscale serve`, and SHALL append the
  address (or the failure) to its per-service output line. Failure to publish
  SHALL NOT fail the run.
- **Dev-origin warning.** Before submitting a run, `pm run` SHALL locate each
  frontend's `next.config.*` and warn when its string literals do not allow the
  service's canonical route hostname and every `dev.dashboard_hosts` entry,
  naming the missing hosts. The check SHALL be textual and SHALL stay silent
  when no config can be located.
- `pm proxy list` SHALL keep its URL column for running rows only; a stopped
  row's mapping is `pm tailscale list`'s business.

## Source of truth

Unchanged: Tailscale's serve config is the only record of what is published.
Automatic publishing writes to it through the same helper `pm tailscale serve`
uses and stores nothing in PM. The daemon's cached view of Serve is invalidated
whenever PM itself changes Serve, so a publish made by `pm run` reaches the next
dashboard snapshot without waiting out the cache TTL.

## Non-Goals

- No Funnel; everything stays tailnet-only.
- No rewriting of a project's `next.config.*` by PM. The warning names the
  hosts; the project owner adds them.
- No change to `GET /api/dashboard`'s schema. `tailnet_urls` keeps its shape;
  only when it is populated changes.
- No detection of the viewer on the server. The client knows its own hostname;
  the daemon serving one snapshot to every viewer does not.

## Affected capabilities

- `local-dev-orchestrator` — dashboard navigation, `pm run` publication and
  pre-flight warnings.
