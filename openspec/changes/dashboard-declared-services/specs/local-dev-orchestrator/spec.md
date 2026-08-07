## MODIFIED Requirements

### Requirement: Read-only PM applications dashboard

The shared proxy SHALL serve an HTML dashboard at
`http://pm.localhost:<proxy_port>/`. For convenience, requests to `/` whose
host is `localhost` or `127.0.0.1` on the same proxy port SHALL serve the same
page. These dashboard hostnames are reserved and SHALL be handled before normal
application route lookup.

The dashboard UI SHALL be implemented as a React application built on the
`aster` design system, whose compiled static assets are embedded in the PM
binary and served by the same loopback proxy. It SHALL NOT require a second
runtime server or stable port. The client SHALL obtain its data from the
read-only `GET /api/dashboard` endpoint. That response SHALL use an explicitly
versioned, dashboard-specific JSON schema and SHALL NOT serialize the raw
process registries.

Chroma SHALL be reserved for meaning. Surface and ink SHALL be neutral and the
accent SHALL be ink, so that embedded application illustrations are the only
chromatic elements on the process view. Where hue appears on a control it SHALL
denote a state. A state that is merely unestablished SHALL be distinguishable
from a warning by shape and not by tone alone, and SHALL NOT be rendered with
more visual weight than a warning.

The dashboard SHALL follow the operating system's colour-scheme preference with
no scripted theme detection, and SHALL offer an explicit override of system,
light, or dark. Selecting system SHALL remove the override rather than record a
third stored value. An override SHALL persist across reloads on the same
browser and SHALL NOT be transmitted to the proxy or recorded in PM state.

The dashboard SHALL show every service declared by a project the manifest
manages, together with every live process tracked by PM, across all workspaces
and projects. It SHALL enumerate declared services from `ports.json`, filtered
to projects present in `manifest.json`, and SHALL join `services.json` for
detached orchestrator services, `foreground-processes.json` for live legacy
commands started with `pm run -- <command>`, and `routes.json` only to project
application URLs. A tracked process whose service is no longer declared SHALL
remain visible, because a live process is an observed fact. A declared service
that has no port allocation SHALL NOT appear, because it cannot be addressed. A
service with multiple hostname aliases SHALL appear once, without duplicate
application cards or rows. Shared database containers, infrastructure ports,
and arbitrary processes that are neither declared nor tracked SHALL NOT appear
as dashboard applications.

Each entry SHALL carry a lifecycle state of `running` when a runtime record
exists and its process is alive, `stopped` when a runtime record exists and its
process is not alive, and `never_started` when the service is declared and has
no runtime record. Visibility SHALL NOT depend on how a service terminated: a
service stopped through `pm stop`, which removes its runtime record, and a
service whose process died leaving a stale record SHALL both be visible and
SHALL both report a non-running state. A `never_started` service SHALL NOT be
counted as needing attention.

At minimum, each entry SHALL display workspace, project, service or executable
name, and lifecycle state. PID, start time, and background/foreground mode
SHALL be reported when a runtime record supplies them and SHALL be absent
rather than defaulted when it does not. A service with a port allocation SHALL
display it whether or not a process is listening. Frontend services with a
navigation target SHALL render as application cards whose whole card is a
single link, preferring a matching Tailnet URL and falling back to the
preferred local hostname URL. Frontend services without a navigation target,
including every `never_started` frontend, SHALL render as unavailable
application cards and SHALL NOT be links. A frontend with a known
workspace/project/service presentation SHALL display its versioned embedded flat
risograph-style illustration and concise product description; the surface those
illustrations are drawn on SHALL NOT follow the colour scheme, because the
artwork carries transparency and would be lost against a dark backing. Other
frontends SHALL retain a neutral fallback visual without becoming hidden.
Backend, infrastructure, unclassified, and foreground processes SHALL render
below the cards as non-navigable summary rows without navigation addresses.
Entries SHALL be grouped or sorted deterministically. A live frontend service
without a matching route SHALL remain visible with routing shown as unavailable,
and a route mismatch SHALL be distinguishable from a missing route. A stale
registry entry MAY be shown in a separate attention state, but MUST NOT be
counted or linked as a running process. When no managed project declares a
service and no process is tracked, the page SHALL show an explicit empty state.
Automatic refresh SHALL defer while an interactive control has focus and SHALL
expose a user-controlled pause/resume action whose accessible name remains
available at every supported viewport.

Serving the dashboard SHALL NOT write to `ports.json`, `services.json`,
`foreground-processes.json`, `routes.json`, or `manifest.json`, and SHALL NOT
allocate, repair, or normalize a port as a side effect of reading a
declaration. When `ports.json` cannot be read or parsed, the dashboard SHALL
degrade to enumerating tracked processes alone and SHALL report the response as
degraded rather than failing the request.

The dashboard's Content-Security-Policy SHALL default to `'none'` and SHALL NOT
permit inline script or inline style. It MAY admit the specific external origins
required to serve the dashboard's typography, and SHALL admit no other third
party. When those origins are unreachable the dashboard SHALL remain fully
legible by falling back to system typefaces.

#### Scenario: dashboard lists applications across projects
- **GIVEN** `work/api/back` and `personal/blog/front` are live in `services.json`
- **WHEN** the user opens `http://pm.localhost:7100/`
- **THEN** the page contains one application entry for each service
- **AND** each entry identifies its workspace, project, service, PID, port, and start time
- **AND** the frontend is a clickable card while the backend is a non-clickable summary row

#### Scenario: a declared service that has never run is listed
- **GIVEN** `personal/social-manager` declares a `front` service with a port allocation in `ports.json`
- **AND** `services.json` holds no record for `personal/social-manager/front`
- **WHEN** the dashboard is rendered
- **THEN** an entry for `personal/social-manager/front` is present with state `never_started`
- **AND** it displays its allocated port
- **AND** it reports no PID and no start time rather than placeholder values
- **AND** it renders as an unavailable card that is not a link
- **AND** it is not counted as needing attention

#### Scenario: visibility does not depend on how a service ended
- **GIVEN** `personal/a/front` was ended with `pm stop`, removing its runtime record
- **AND** `personal/b/front` died leaving a stale record in `services.json`
- **AND** neither process is alive
- **WHEN** the dashboard is rendered
- **THEN** both services are present
- **AND** neither reports state `running`
- **AND** neither is counted or linked as a running process

#### Scenario: a live process whose declaration was removed stays visible
- **GIVEN** `services.json` holds a live record for `personal/c/legacy`
- **AND** `ports.json` no longer declares a `legacy` service for `personal/c`
- **WHEN** the dashboard is rendered
- **THEN** the entry for `personal/c/legacy` is present with state `running`

#### Scenario: an unmanaged project is excluded
- **GIVEN** `ports.json` holds allocations for `personal/removed`
- **AND** `manifest.json` no longer manages `personal/removed`
- **WHEN** the dashboard is rendered
- **THEN** no entry for `personal/removed` appears

#### Scenario: serving the dashboard does not mutate PM state
- **GIVEN** a request to `GET /api/dashboard`
- **WHEN** the response is produced
- **THEN** `ports.json`, `services.json`, `foreground-processes.json`, `routes.json`, and `manifest.json` are byte-identical to their pre-request contents
- **AND** no port allocation is created or altered

#### Scenario: unreadable port allocations degrade rather than fail
- **GIVEN** `ports.json` is missing or malformed
- **AND** `services.json` holds one live record
- **WHEN** the client requests `GET /api/dashboard`
- **THEN** the response succeeds
- **AND** it contains the tracked process
- **AND** it reports the snapshot as degraded

#### Scenario: dashboard deduplicates hostname aliases
- **GIVEN** `default/blog/front` has routes `front.blog.default.localhost` and `front.blog.localhost`
- **WHEN** the dashboard is rendered
- **THEN** it shows one `default/blog/front` application entry
- **AND** the card's preferred clickable URL uses `front.blog.localhost`

#### Scenario: dashboard data API is versioned and read-only
- **WHEN** the client requests `GET /api/dashboard`
- **THEN** the response declares `schema_version` `2`
- **AND** `pid`, `started_at`, and `mode` are omitted for entries with no runtime record
- **AND** a mutating method is rejected without touching PM state
