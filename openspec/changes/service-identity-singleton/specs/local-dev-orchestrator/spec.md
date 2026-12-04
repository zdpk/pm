## ADDED Requirements

### Requirement: Latest managed execution
PM SHALL serialize lifecycle mutations in one daemon and assign ordered durable
request generations. Within a service or explicit exclusive group, a newer
admitted intent SHALL supersede older pending or starting work. A managed run
SHALL replace even a healthy previous execution. Ordinary foreground commands
MUST remain independently runnable.

#### Scenario: New run arrives during startup
- **GIVEN** a managed screen is starting
- **WHEN** another run for the same exclusive group is admitted
- **THEN** the older startup is cleaned up before the newer execution starts
- **AND** the latest admitted intent is the only one that can finish running

#### Scenario: Stop supersedes startup
- **GIVEN** a managed service is starting
- **WHEN** a newer stop for that service is admitted
- **THEN** the service ends stopped and the older start cannot revive it

### Requirement: Explicit service selection and role grouping
PM SHALL use `default_services` when present and otherwise select all declared
services. Selection containing multiple members of one `exclusive_group` MUST
fail before starting or stopping services. Group identity SHALL be project-local.

#### Scenario: Korion screen switch
- **GIVEN** API and Storybook are running and Storybook shares a group with Web
- **WHEN** Web is selected explicitly
- **THEN** Storybook stops before Web starts and API remains running

### Requirement: Verified replacement and recovery
PM SHALL journal process identity before exec, verify ownership before signals,
and wait for the owned process group and allocated port before replacement.
Unowned port conflicts MUST NOT cause termination or reallocation. A failed latest
start SHALL remain failed without replaying the previous execution. On daemon
restart, interrupted transitions SHALL fail and verified running executions SHALL
be retained, subject to explicit exclusive-group reconciliation.

#### Scenario: Leader exits before its child
- **GIVEN** a recorded leader is gone and a known group member survives
- **WHEN** PM stops the service
- **THEN** it verifies the surviving member identity and terminates the group
- **AND** success is reported only when the owned group is empty

#### Scenario: PID was reused
- **GIVEN** the recorded PID now has a different start identity
- **WHEN** PM is asked to replace the service
- **THEN** PM reports an ownership error and sends no signal to that process

#### Scenario: Crash during launch
- **GIVEN** the daemon exits during startup
- **WHEN** a replacement daemon recovers its journals
- **THEN** incomplete launches are cleaned up or reported as ownership failures
- **AND** old admitted requests are not replayed

### Requirement: Explicit external adapters
A service declared `external: true` SHALL own only its adapter process and SHALL
preserve its external listener during stop. Such services MUST NOT join an
exclusive group.

#### Scenario: Compose log follower replacement
- **GIVEN** an external server and its PM adapter are running
- **WHEN** the adapter is rerun
- **THEN** the old adapter stops and one new adapter starts
- **AND** PM leaves the external listener intact

### Requirement: Read-only lifecycle presentation
The dashboard SHALL distinguish service roles and show queued, starting,
stopping, stopped, running and failed states without writing runtime registries.
Only running services with usable routes SHALL expose navigation.

#### Scenario: Distinct Korion cards
- **GIVEN** Korion Web, Storybook and Wireframe are declared
- **WHEN** the dashboard renders
- **THEN** their names identify the different roles
- **AND** a failed or starting card does not navigate to an old route

## MODIFIED Requirements

### Requirement: `pm run` orchestrated service startup
For a project declaring services, PM SHALL prepare configured infrastructure,
ensure its daemon is running, and submit the selected services to the daemon.
Bare `pm run` SHALL select `default_services` when nonempty and otherwise all
services. A service identifier SHALL select only that declared service. Invalid
selection SHALL fail before lifecycle mutation. Managed command overrides SHALL
use the declared service identity, working directory, policy and port.

#### Scenario: Explicit default set
- **GIVEN** defaults select API and Storybook while Web is also declared
- **WHEN** bare `pm run` is invoked
- **THEN** only API and Storybook are submitted for replacement

#### Scenario: Managed command override
- **GIVEN** a declared Storybook service
- **WHEN** `pm run @prod/korion --service storybook -- pnpm dev` is invoked
- **THEN** the override replaces the same managed service using its declared directory and allocation

### Requirement: Service and route lifecycle reconciliation
`services.json` SHALL record process identity and lifecycle facts. A PID alone
MUST NOT establish ownership when a recorded start identity is available.
`routes.json` SHALL remain a derived projection and registration SHALL replace
all prior aliases of the same service. Stop SHALL remove its routes and retain
its stopped record after verified termination. Rerun SHALL replace the previous
execution and register routes only after readiness. Failed replacements SHALL
retain diagnostics without a stale route. Read-only consumers MUST NOT rewrite
runtime registries.

#### Scenario: Explicit stop preserves diagnostics
- **GIVEN** a recorded managed service and its route aliases
- **WHEN** the service is successfully stopped
- **THEN** all aliases are removed and its runtime record has stopped phase

#### Scenario: Rerun replaces a healthy service
- **GIVEN** a service is running with healthy routes
- **WHEN** another managed run is admitted for it
- **THEN** its old group stops before the new generation starts
- **AND** only the ready new generation receives routes
