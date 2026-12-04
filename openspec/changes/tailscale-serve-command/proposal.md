> Superseded by [meshnet-remote-access](../meshnet-remote-access/proposal.md). This proposal records the earlier Tailscale design.

## Why

PM already reads Tailscale Serve. The dashboard and `pm proxy list` look up a
running frontend's upstream port in Serve's config and, when a handler proxies
it, show the tailnet address instead of the `*.localhost` route. `pm run` even
retargets that handler when a service's port allocation moves.

Creating the handler is the one step PM does not do. Publishing a service means
opening `ports.json`, finding the service's port, choosing an HTTPS port nobody
else uses, and typing:

```bash
tailscale serve --bg --https=13443 --yes http://127.0.0.1:16765
```

Nothing ties `13443` or `16765` back to `personal/databank/front` except the
user's memory. On one real machine that produced a `databank` whose `front` is
published and whose `learn` and `fanding` are not, two handlers whose HTTPS port
is a project's *infra* port number, and no way to answer "which of my apps are
on the tailnet?" without joining `tailscale serve status` against `ports.json`
by hand.

## What Changes

Add `pm tailscale` with three subcommands.

- `pm tailscale serve [service] [project] [--https <port>]` SHALL publish the
  named service, or every declared **frontend** service when none is named, by
  invoking `tailscale serve --bg --https=<port> --yes http://127.0.0.1:<upstream>`
  with the upstream taken from `ports.json`. The HTTPS port SHALL be the lowest
  free `N443` from `8443` upward, skipping ports Serve already publishes on and
  ports PM has allocated to any service, unless `--https` pins it for a single
  named service. A service whose upstream is already published SHALL be reported
  and left as is.
- `pm tailscale unserve [service] [project]` SHALL remove every handler that
  proxies the named service's upstream, or every declared service's upstream
  when none is named, with `tailscale serve --https=<port> off`.
- `pm tailscale list` (alias `ls`) SHALL print every Serve handler that proxies
  a loopback port, joined to the PM service that owns that port, with the
  service's live status and tailnet URL. `--all` SHALL add declared frontend
  services that are not published.
- Target grammar follows `pm stop` and `pm logs`: `[service] [project]`, with a
  lone token tried as a project before falling back to a service of the current
  project, and `@workspace/project` to disambiguate.

Current behaviour, for contrast: the only way to publish is the raw `tailscale`
command, and the only way to audit is to read its JSON.

## Source of truth

Tailscale's serve config remains the **only** record of which HTTPS port fronts
which upstream. PM SHALL NOT persist a copy in `ports.json`, `routes.json`, or a
new file. The dashboard, `pm proxy list`, and the startup retarget already
derive the mapping from Serve on every read; a second store would be a second
thing to drift.

## Non-Goals

- **No Funnel.** Everything stays tailnet-only. Public exposure is a different
  trust decision and a different command.
- **No automatic publish on `pm run`.** Publishing widens who can reach a
  service; that stays an explicit act. The existing retarget on port move is
  unchanged.
- **No change to what the dashboard shows.** A tailnet address is still attached
  only to a running frontend; `serve` says so when it publishes a stopped one.
- **No `--json`.** `tailscale serve status --json` is the machine surface.
- No change to `pm proxy list`, `/api/dashboard`, or their schema.

## Affected capabilities

- `local-dev-orchestrator` — tailnet publication of declared services.
