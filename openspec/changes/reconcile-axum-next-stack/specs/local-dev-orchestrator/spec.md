## MODIFIED Requirements

### Requirement: Next.js convention — pnpm and Turbopack

For Next.js services, the system SHALL use pnpm as the package manager and
Turbopack as the development bundler by convention. When the resolved
framework is `nextjs` and the user has not provided a `dev_cmd`, the
orchestrator SHALL resolve the command to `pnpm next dev --turbopack`.

The bundled Next.js inputs under `configs/ts/nextjs/` SHALL use
`pnpm-lock.yaml` as the authoritative lockfile, a frozen pnpm install for
reproducible builds, `pnpm build`, and Next.js standalone output. Initialization
and checks SHALL diagnose a conflicting npm, Yarn, or Bun lockfile but SHALL NOT
delete or rewrite it automatically.

#### Scenario: Next.js default uses pnpm and Turbopack

- **GIVEN** a service resolves to framework `nextjs`
- **AND** the service does not define `dev_cmd`
- **WHEN** PM resolves the service command
- **THEN** the command is `pnpm next dev --turbopack`

#### Scenario: Explicit command remains authoritative

- **GIVEN** a Next.js service explicitly defines `dev_cmd: pnpm dev`
- **WHEN** PM resolves the service command
- **THEN** PM preserves `pnpm dev`
- **AND** PM does not replace it with the framework default

#### Scenario: Conflicting lockfile is reported without mutation

- **GIVEN** a project selected the bundled Next.js convention
- **AND** the project contains `package-lock.json`
- **WHEN** PM initializes or checks the project's managed configuration
- **THEN** PM reports that the pnpm convention requires an explicit migration
- **AND** `package-lock.json` is unchanged

## ADDED Requirements

### Requirement: Framework services consume the PM-assigned application port

Before spawning a service, PM SHALL project its already-assigned port into the
canonical variable for the service's `port_kind`. A backend SHALL receive
`APP_PORT` and `APP_HOST=127.0.0.1`; a frontend SHALL receive
`FRONTEND_PORT`.

When the resolved framework is `nextjs`, PM SHALL additionally set `PORT` to
the same value as `FRONTEND_PORT`, because Next.js consumes `PORT`. This alias
SHALL be derived in memory for that child process, SHALL NOT be persisted to
`.env` or `ports.json`, and SHALL NOT require shell interpolation. An explicit
`dev_cmd` SHALL remain unchanged.

#### Scenario: Next.js receives the assigned port through both contracts

- **GIVEN** PM assigned frontend port `15532` to a Next.js service
- **WHEN** PM spawns the service
- **THEN** the child environment contains `FRONTEND_PORT=15532`
- **AND** the child environment contains `PORT=15532`
- **AND** no project file is modified

#### Scenario: Axum receives backend host and port

- **GIVEN** PM assigned backend port `24567` to an Axum service
- **WHEN** PM spawns the service
- **THEN** the child environment contains `APP_PORT=24567`
- **AND** the child environment contains `APP_HOST=127.0.0.1`
- **AND** no frontend alias is required

#### Scenario: Explicit command does not add a shell

- **GIVEN** a Next.js service defines an explicit command with literal
  arguments
- **WHEN** PM spawns the service with its assigned port
- **THEN** PM invokes the program and arguments directly
- **AND** adds the `PORT` alias through the child environment
- **AND** does not evaluate shell metacharacters or variable substitutions
