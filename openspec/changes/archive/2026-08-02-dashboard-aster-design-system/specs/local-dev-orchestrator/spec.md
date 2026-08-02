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

The dashboard SHALL show every live process started and tracked by PM across
all workspaces and projects. It SHALL use `services.json` for detached
orchestrator services, `foreground-processes.json` for live legacy commands
started with `pm run -- <command>`, `ports.json` to classify service port kinds,
and `routes.json` only to project application URLs. A service with multiple
hostname aliases SHALL appear once, without duplicate application cards or
rows. Shared database containers and arbitrary processes that are not tracked
by either process registry SHALL NOT appear as dashboard applications.

At minimum, each entry SHALL display workspace, project, background/foreground
mode, PID, start time, and a service or executable name. Background services
SHALL also display their upstream port. Frontend services with a navigation
target SHALL render as application cards whose whole card is a single link,
preferring a matching Tailnet URL and falling back to the preferred local
hostname URL. Frontend services without a navigation target SHALL render as
unavailable application cards and SHALL NOT be links. A frontend with a known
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
counted or linked as a running process. When no processes are tracked, the page
SHALL show an explicit empty state. Automatic refresh SHALL defer while an
interactive control has focus and SHALL expose a user-controlled pause/resume
action whose accessible name remains available at every supported viewport.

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

#### Scenario: dashboard deduplicates hostname aliases
- **GIVEN** `default/blog/front` has routes `front.blog.default.localhost` and `front.blog.localhost`
- **WHEN** the dashboard is rendered
- **THEN** it shows one `default/blog/front` application entry
- **AND** the card's preferred clickable URL uses `front.blog.localhost`

#### Scenario: direct loopback hosts serve the dashboard
- **WHEN** the user opens `http://localhost:7100/` or `http://127.0.0.1:7100/`
- **THEN** the same read-only applications dashboard is returned

#### Scenario: dashboard data API is versioned and read-only
- **WHEN** the client requests `GET /api/dashboard`
- **THEN** the response contains `schema_version: 1` and the projected dashboard entries
- **AND** it contains no environment values, credentials, logs, or command arguments
- **AND** `HEAD` returns the same metadata without a body
- **AND** mutation methods are rejected

#### Scenario: exact Tailnet dashboard host is allowed
- **GIVEN** `dev.dashboard_hosts` contains `devbox.example.ts.net`
- **AND** a local Tailnet reverse proxy forwards that Host to `127.0.0.1:7100`
- **WHEN** the user opens the configured Tailnet HTTPS URL
- **THEN** the same read-only dashboard is returned
- **AND** a different Tailnet hostname is handled as an unknown app route

#### Scenario: foreground command is visible without sensitive arguments
- **GIVEN** `pm run -- pnpm worker --token secret` has a live child process
- **WHEN** the dashboard is rendered
- **THEN** the process is labeled Foreground with its project, executable name, PID, and start time
- **AND** neither `--token` nor `secret` appears in the dashboard or registry

#### Scenario: Tailnet frontend links follow active Serve mappings
- **GIVEN** Tailscale Serve proxies a Tailnet HTTPS URL to a live PM frontend service's loopback port
- **WHEN** the dashboard is rendered
- **THEN** that frontend card navigates to the Tailnet HTTPS URL
- **AND** mappings to non-loopback targets are ignored

#### Scenario: route projection is missing
- **GIVEN** a live frontend service exists in `services.json` but has no matching entry in `routes.json`
- **WHEN** the dashboard is rendered
- **THEN** the service remains listed
- **AND** its URL is marked unavailable rather than inventing a route

#### Scenario: stale PID is not linked as a running app
- **GIVEN** a service record remains after its PID has exited
- **WHEN** the dashboard is rendered
- **THEN** the entry is marked as stopped or omitted from the running list
- **AND** it has no clickable application URL
- **AND** rendering the page does not modify either state file

#### Scenario: dashboard has no mutation actions
- **WHEN** the dashboard is rendered
- **THEN** it contains no controls that start, stop, restart, or otherwise mutate applications
- **AND** it does not expose environment values, credentials, or log contents

#### Scenario: Colour appears only where it carries state

- **GIVEN** the process view lists running services and their embedded
  illustrations
- **WHEN** the page is rendered in either colour scheme
- **THEN** the illustrations are the only chromatic elements outside status marks
- **AND** every hue on a control corresponds to a running, warning, or failed state

#### Scenario: Unestablished state is not mistaken for a warning

- **GIVEN** one project reports a warning diagnostic
- **AND** another reports a state that is not classified as positive, negative,
  or neutral
- **WHEN** both are rendered
- **THEN** the unestablished state is distinguished by border style, not tone alone
- **AND** it does not carry a filled surface

#### Scenario: System preference is followed without script

- **GIVEN** no theme override has been chosen
- **WHEN** the operating system reports a dark colour-scheme preference
- **THEN** the dashboard renders dark
- **AND** no scripted preference detection is required for it to do so

#### Scenario: Choosing system clears the override

- **GIVEN** a reader has pinned the light theme
- **WHEN** the reader selects system
- **THEN** the override attribute is removed from the document element
- **AND** the dashboard resumes following the operating system

#### Scenario: Typography origins are the only admitted third party

- **WHEN** the dashboard index response is served
- **THEN** its Content-Security-Policy admits the font stylesheet and font file
  origins
- **AND** it still forbids inline script and inline style
- **AND** it admits no other external origin

#### Scenario: Blocked or unreachable font origins stay legible

- **GIVEN** the font origins cannot be reached
- **WHEN** the dashboard renders
- **THEN** text is displayed in system typefaces
- **AND** no content is left unstyled or hidden
