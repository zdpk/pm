## ADDED Requirements

### Requirement: `pm tailscale serve` publishes declared services on the tailnet

The CLI SHALL provide `pm tailscale serve [service] [project] [--https <port>]`.

The command SHALL resolve the project with the same rules as `pm stop`: an
explicit second positional is the project; a lone positional is tried as a
project name and, failing that, as a service of the current project; a
`@workspace/project` token always names a project; no positional means the
current project. The service SHALL be validated against the project's entry in
`ports.json`, and an unknown service SHALL fail naming the declared services.

When no service is named, the command SHALL select every service whose declared
kind is `frontend`, in key order, and SHALL fail with the declared services
listed when the project declares none. When a service is named it SHALL be
selected whatever its kind.

For each selected service the command SHALL read the upstream port from
`ports.json` and invoke
`tailscale serve --bg --https=<https> --yes http://127.0.0.1:<upstream>`.
The HTTPS port SHALL be `--https` when given, otherwise the lowest port of the
form `N443` with `N` from 8 upward that Serve does not already publish on and
that PM has not allocated to any service or shared instance. `--https` SHALL be
rejected when more than one service is selected, and SHALL be rejected when
Serve already publishes on that port, naming the upstream and the PM service
behind it.

A selected service whose upstream port a Serve handler already proxies SHALL be
reported with its existing address and SHALL NOT be re-published or moved.

On success the command SHALL print each published address. When the published
service is not running it SHALL say so and how to start it, because the
dashboard attaches a tailnet address only to a running service.

The command SHALL NOT write `ports.json`, `routes.json`, `services.json`, or any
other PM state file. Tailscale's serve configuration SHALL remain the only
record of the mapping.

#### Scenario: publishing every frontend of a project

- **GIVEN** `personal/databank` declares `front` (frontend, 16765), `learn`
  (frontend, 14000), and `back` (backend, 25000)
- **AND** Serve publishes `:443`, `:8443`, and `:9443` and nothing proxies 16765 or 14000
- **WHEN** the user runs `pm tailscale serve databank`
- **THEN** `front` is published on `:10443` proxying `127.0.0.1:16765`
- **AND** `learn` is published on `:11443` proxying `127.0.0.1:14000`
- **AND** `back` is not published
- **AND** both addresses are printed

#### Scenario: an already published service is left alone

- **GIVEN** Serve already proxies `127.0.0.1:16765` on `:13443`
- **WHEN** the user runs `pm tailscale serve front databank`
- **THEN** no `tailscale serve` command is issued
- **AND** the output names `https://<host>:13443/` as the existing address

#### Scenario: a backend is published only by name

- **GIVEN** the same declarations
- **WHEN** the user runs `pm tailscale serve back databank`
- **THEN** `back` is published on the next free `N443` port

#### Scenario: `--https` collides with an existing handler

- **GIVEN** Serve publishes the PM dashboard on `:9443`
- **WHEN** the user runs `pm tailscale serve front databank --https 9443`
- **THEN** the command fails
- **AND** the message names `127.0.0.1:7100` as the current upstream of `:9443`
- **AND** nothing is changed

#### Scenario: allocated ports are not used as HTTPS ports

- **GIVEN** `ports.json` allocates 10443 to some frontend service
- **AND** Serve publishes on `:8443` and `:9443` only
- **WHEN** a service is published without `--https`
- **THEN** it is published on `:11443`

### Requirement: `pm tailscale unserve` removes a service's tailnet mapping

The CLI SHALL provide `pm tailscale unserve [service] [project]` with the same
target grammar as `serve`. When a service is named, the command SHALL remove
every Serve handler that proxies that service's upstream port by invoking
`tailscale serve --https=<port> off` for each, and SHALL report a service with
no handler as not served without failing. When no service is named, it SHALL do
so for every service the project declares, whatever the kind, and SHALL report
when nothing was published.

#### Scenario: removing a project's mappings

- **GIVEN** Serve proxies `127.0.0.1:16765` on `:13443` and `127.0.0.1:14000` on `:11443`
- **WHEN** the user runs `pm tailscale unserve databank`
- **THEN** `tailscale serve --https=13443 off` and `tailscale serve --https=11443 off` are issued
- **AND** both removed addresses are printed

#### Scenario: unserving a service that is not published

- **GIVEN** nothing proxies `127.0.0.1:25000`
- **WHEN** the user runs `pm tailscale unserve back databank`
- **THEN** the command succeeds and reports that `personal/databank/back` is not served

### Requirement: `pm tailscale list` joins Serve handlers to PM services

The CLI SHALL provide `pm tailscale list`, with the alias `pm tailscale ls`. It
SHALL read `tailscale serve status --json`, keep every handler that proxies a
loopback port, and print one row per handler with the HTTPS port, the upstream
port, the `workspace/project/service` that `ports.json` allocates that upstream
to, that service's live status as `pm proxy list` reports it, and the tailnet
URL. A handler whose upstream is the PM proxy port SHALL be labelled as the
dashboard; a handler whose upstream matches no PM service SHALL be labelled
unknown rather than omitted. Rows SHALL be ordered by HTTPS port.

With `--all` (`-a`) the listing SHALL append every declared frontend service
that no handler proxies. The summary SHALL state how many handlers are served
and, when frontends are hidden by the absence of `--all`, how many and how to
reveal them.

The command SHALL NOT write any PM state file and SHALL NOT change Serve
configuration. When the Tailscale CLI is not available the command SHALL fail
with a message saying so.

#### Scenario: listing published apps

- **GIVEN** Serve proxies `127.0.0.1:7100` on `:443`, `127.0.0.1:15034` on `:17443`, and `127.0.0.1:1` on `:30443`
- **AND** `ports.json` allocates 15034 to `personal/asterisk/front`, which is running
- **WHEN** the user runs `pm tailscale list`
- **THEN** the `:443` row is labelled `pm dashboard`
- **AND** the `:17443` row names `personal/asterisk/front` with a running status and `https://<host>:17443/`
- **AND** the `:30443` row is labelled unknown

#### Scenario: `--all` reveals unpublished frontends

- **GIVEN** `personal/databank/learn` is a declared frontend that no handler proxies
- **WHEN** the user runs `pm tailscale list --all`
- **THEN** a row for `personal/databank/learn` appears with no HTTPS port and no URL
