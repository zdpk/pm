## ADDED Requirements

### Requirement: Dashboard links depend on where the viewer is

The dashboard client SHALL classify the hostname it was loaded from as a local
viewer when it is `localhost`, `127.0.0.1`, `::1`, or any name ending in
`.localhost`, and as a remote viewer otherwise.

For a running frontend, the client SHALL link the app's first Tailnet address
when it has one. Without one, a local viewer SHALL be linked to the app's local
route URL, and a remote viewer SHALL NOT be linked anywhere: the card SHALL
render as unavailable and its tooltip SHALL name the `pm tailscale serve`
command that would publish the service.

The read model SHALL report a service's Tailnet addresses whenever Serve proxies
its upstream port, whether the service is running, stopped, in transition, or
declared but never started. The client SHALL NOT link a non-running app, and
SHALL show a non-running app's Tailnet address in its tooltip so a stopped app
can be told apart from one that was never published.

#### Scenario: a remote viewer is not handed a local route

- **GIVEN** the dashboard is loaded from `https://my-machine.example.ts.net/`
- **AND** `prod/ecotable/web` is running with a local route and no Tailnet address
- **WHEN** its card renders
- **THEN** the card is not a link
- **AND** its tooltip reads `No tailnet address · pm tailscale serve web @prod/ecotable`

#### Scenario: a local viewer keeps the local route

- **GIVEN** the dashboard is loaded from `http://pm.localhost:7100/`
- **AND** the same app
- **WHEN** its card renders
- **THEN** the card links to `http://web.ecotable.prod.localhost:7100/`

#### Scenario: a stopped app shows its Tailnet address without linking it

- **GIVEN** Serve proxies `127.0.0.1:16765` on `:13443`
- **AND** `personal/databank/front` on port 16765 is stopped
- **WHEN** its card renders for any viewer
- **THEN** the card is not a link
- **AND** its tooltip names `https://my-machine.example.ts.net:13443/` as not running

### Requirement: `pm run` publishes frontends when configured to

`config.json` SHALL accept `dev.tailscale_auto_serve`, a boolean defaulting to
`false`. When it is `true`, after `pm run` has published a frontend service's
route, PM SHALL ensure a Serve handler proxies the service's upstream port,
choosing the HTTPS port by the same rule as `pm tailscale serve` and leaving an
existing handler untouched. The per-service output line SHALL end with the
Tailnet address. When publishing fails the line SHALL say why, and the run
SHALL still succeed. Services whose declared kind is not `frontend` SHALL NOT
be published. After PM changes Serve it SHALL invalidate the daemon's cached
Serve view so the next dashboard snapshot reflects the change.

#### Scenario: a frontend is published on start

- **GIVEN** `dev.tailscale_auto_serve` is `true`
- **AND** nothing proxies `127.0.0.1:14000`
- **WHEN** `pm run learn databank` reports the service ready
- **THEN** Serve proxies `127.0.0.1:14000` on the next free `N443` port
- **AND** the output line reads `personal/databank/learn: running (request N) → https://<host>:<port>/`

#### Scenario: publishing failure does not fail the run

- **GIVEN** `dev.tailscale_auto_serve` is `true` and the Tailscale CLI is absent
- **WHEN** a frontend becomes ready
- **THEN** the service is reported running
- **AND** the line ends with `(tailscale publish failed: ...)`

#### Scenario: off by default

- **GIVEN** `config.json` has no `tailscale_auto_serve`
- **WHEN** a frontend becomes ready
- **THEN** Serve is not consulted or changed

### Requirement: `pm run` warns about Next dev origins PM will use

Before submitting a run, for each selected service whose kind is `frontend`,
`pm run` SHALL locate a `next.config.*` file: in the service directory; else the
project's only such file; else the one whose directory, relative to the project,
appears in the text of the launch script named by `dev_cmd`. When none is
located the service SHALL NOT be warned about.

When a config is located, the required hosts SHALL be the service's canonical
route hostname plus every entry of `dev.dashboard_hosts`. `pm run` SHALL warn,
naming the service, the config path relative to the project, and the missing
hosts, when the file does not contain `allowedDevOrigins`, or when a required
host matches none of the file's string literals, where a literal `*.suffix`
matches any host ending in `.suffix`. The warning SHALL NOT block the run and
SHALL NOT modify the file.

#### Scenario: a config that allows only loopback is warned about

- **GIVEN** `prod/ecotable/web` has `web/next.config.ts` with `allowedDevOrigins: ["127.0.0.1"]`
- **AND** `dev.dashboard_hosts` is `["my-machine.example.ts.net"]`
- **WHEN** the user runs `pm run web ecotable`
- **THEN** a warning names `web/next.config.ts` and the hosts `web.ecotable.prod.localhost, my-machine.example.ts.net`
- **AND** the run proceeds

#### Scenario: a config reached through a launch script is found

- **GIVEN** `personal/databank/learn` has `dir: .` and `dev_cmd: sh scripts/run-assetx2-learn-pm.sh`
- **AND** that script names `app/frontend/assetx2-learn`, which holds a `next.config.ts` without `allowedDevOrigins`
- **WHEN** the user runs `pm run learn databank`
- **THEN** the warning names `app/frontend/assetx2-learn/next.config.ts`

#### Scenario: wildcards and literals elsewhere in the file satisfy the check

- **GIVEN** a config with `const HOST = 'my-machine.example.ts.net'` and `allowedDevOrigins: [HOST, '*.localhost']`
- **WHEN** the check runs
- **THEN** no warning is printed
