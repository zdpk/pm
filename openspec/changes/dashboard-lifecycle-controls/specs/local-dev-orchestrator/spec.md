## ADDED Requirements

### Requirement: Dashboard lifecycle controls are opt-in and same-origin only

`config.json` SHALL accept `dev.dashboard_lifecycle_controls`, a boolean
defaulting to `false`, read on every request so a change needs no restart.

When it is `true`, `GET /api/dashboard` SHALL include `lifecycle_controls:
true` and SHALL include `error` on every app whose status is `failed`, taken
from the service record or the operation ledger. Both fields SHALL be omitted
otherwise, and `schema_version` SHALL remain 2.

The daemon SHALL route `POST /api/lifecycle` on a dashboard host to a handler
that refuses with 405 any method other than POST; with 403 any request lacking
a `Content-Type` starting with `application/json`, lacking the header
`x-pm-dashboard: lifecycle`, carrying an `Origin` whose hostname is not the
request's own hostname (compared without port or case), or carrying a
`Sec-Fetch-Site` other than `same-origin` or `none`; with 404 any request
made while the setting is `false`; with 400 a body over 4 KiB, not JSON, or
whose identifiers are empty, longer than 128 characters, or outside
`[A-Za-z0-9._-]`; and with 404 a project the manifest does not manage or a
service that is neither declared in `.project.yaml` nor, for `stop`, present in
the service registry.

An accepted request SHALL be submitted to the daemon's lifecycle socket with
the same `Request` shape `pm run` and `pm stop` send, with the daemon's own
environment as the invocation environment, and SHALL be answered 202 without
waiting for execution. The outcome SHALL be logged by the daemon and reflected
through the snapshot.

The guard SHALL NOT be relaxed for loopback: a page on any origin in the same
browser can reach `*.localhost`.

#### Scenario: the embedded client stops a service

- **GIVEN** `dev.dashboard_lifecycle_controls` is `true`
- **AND** the request carries `Content-Type: application/json`, `x-pm-dashboard: lifecycle`, and `Origin: https://my-machine.example.ts.net`
- **AND** the body is `{"workspace":"personal","project":"databank","service":"learn","action":"stop"}`
- **WHEN** it is posted to `https://my-machine.example.ts.net/api/lifecycle`
- **THEN** the daemon answers 202
- **AND** the next snapshot reports `personal/databank/learn` as stopping, then stopped

#### Scenario: a cross-site page cannot forge the request

- **GIVEN** the same configuration
- **AND** a request with `Content-Type: text/plain` and no `x-pm-dashboard` header, as an HTML form can send
- **WHEN** it is posted to `http://pm.localhost:7100/api/lifecycle`
- **THEN** the daemon answers 403 and submits nothing
- **AND** a request with the header but `Origin: https://evil.example` is also answered 403

#### Scenario: off means absent

- **GIVEN** `dev.dashboard_lifecycle_controls` is `false`
- **WHEN** a well-formed client request is posted
- **THEN** the daemon answers 404
- **AND** `GET /api/dashboard` carries no `lifecycle_controls` field

#### Scenario: an unknown service is refused before submission

- **GIVEN** the setting is `true`
- **WHEN** the body names service `nope` of `personal/databank`
- **THEN** the daemon answers 404 naming the service and submits nothing

### Requirement: Cards offer start and stop when the daemon enables it

When a snapshot carries `lifecycle_controls: true`, every frontend card SHALL
show an actions button beside the card — never inside its link — that opens a
menu with *Stop <service>* while the app is running or *Run <service>*
otherwise, plus *Run all of <project>* and *Stop all of <project>*, which
address the project with `service: null`. Choosing an item SHALL post the
request with the client header and, on 202, refresh the snapshot at once and
again shortly after. A refusal SHALL be shown inline as an alert and SHALL NOT
alter the card. While an app is queued, starting, or stopping, or a request for
it is in flight, the items SHALL be disabled and the button SHALL show a busy
indicator. A failed app's tooltip SHALL show its `error`. Without the flag no
button SHALL render.

#### Scenario: stopping from the menu

- **GIVEN** a running frontend and `lifecycle_controls: true`
- **WHEN** the user opens its actions and chooses *Stop front*
- **THEN** `POST /api/lifecycle` is sent with the service target and `stop`
- **AND** the menu closes and the snapshot is requested again

#### Scenario: a refusal is shown without changing the card

- **GIVEN** the daemon answers 403 with a reason
- **WHEN** the user chooses an action
- **THEN** the reason appears as an alert
- **AND** the card still links where it did

#### Scenario: no flag, no controls

- **GIVEN** a snapshot without `lifecycle_controls`
- **THEN** no actions button renders
