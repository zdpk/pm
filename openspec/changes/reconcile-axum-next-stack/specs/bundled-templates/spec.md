## ADDED Requirements

### Requirement: Stack Docker templates match their package and runtime contracts

Bundled stack Dockerfiles SHALL use the same package manager, lockfile, build
mode, and runtime-port contract documented for that stack.

The Axum template SHALL build with the committed Cargo lockfile in locked mode,
run as a non-root user, avoid baking secrets, and use an application-defined
`APP_HOST`/`APP_PORT` runtime fallback without representing that container port
as a PM local host-port allocation.

The Next.js template SHALL use Corepack/pnpm, `pnpm-lock.yaml`,
`pnpm install --frozen-lockfile`, `pnpm build`, standalone output, a non-root
runtime user, and `PORT`. It SHALL NOT select `package-lock.json`, `npm ci`, or
`npm run build`.

#### Scenario: Axum image uses a locked build and runtime port

- **GIVEN** a generated Axum project contains `Cargo.toml` and `Cargo.lock`
- **WHEN** its bundled Dockerfile is built
- **THEN** the build invokes Cargo in locked mode
- **AND** the runtime process runs as a non-root user
- **AND** the application can bind the runtime `APP_PORT`

#### Scenario: Next.js image uses the pnpm lockfile

- **GIVEN** a generated Next.js project contains `package.json` and
  `pnpm-lock.yaml`
- **WHEN** its bundled Dockerfile is built
- **THEN** dependencies are installed with pnpm frozen-lockfile semantics
- **AND** the build uses `pnpm build`
- **AND** the runtime starts the standalone server as a non-root user

#### Scenario: Container metadata does not allocate a PM host port

- **GIVEN** either stack Dockerfile declares a container fallback port
- **WHEN** a project is run locally through PM
- **THEN** PM still uses the project's recorded frontend or backend assignment
- **AND** the Dockerfile does not create, release, or reassign a PM port
