## ADDED Requirements

### Requirement: Bundled Axum guidance consumes PM port and infrastructure authorities

The bundled Axum standard SHALL describe PM's delivered local runtime contract
without defining a second port allocator. It SHALL direct PM-managed projects
to obtain backend ports through `pm ports assign` or orchestrator startup,
shared PostgreSQL/Redis ports through `pm ports shared`, and runtime values
through `pm run`.

The standard SHALL use `{workspace}_{project}` for the local database name and
`{workspace}:{project}` for the Redis key prefix. It SHALL NOT prescribe an
`_local` suffix, per-project PostgreSQL/Redis host-port ranges, a handwritten
central port registry, or PM-driven `.env` repair.

#### Scenario: Axum standard matches shared infrastructure

- **GIVEN** a maintainer reads the bundled Axum standard
- **WHEN** they follow its PM-managed local-development workflow
- **THEN** PostgreSQL and Redis use the values shown by `pm ports shared`
- **AND** the application receives `DATABASE_URL`, `REDIS_URL`, and
  `REDIS_KEY_PREFIX` through `pm run`
- **AND** no per-project database or Redis port is allocated

#### Scenario: Database identity matches the runtime

- **GIVEN** workspace `work` and project `my-api`
- **WHEN** the standard demonstrates its local database identity
- **THEN** it uses `work_my_api`
- **AND** it does not use `work_my_api_local`

#### Scenario: PM does not repair application-owned environment files

- **GIVEN** an application-owned `.env` contains a stale port
- **WHEN** PM assigns or injects a different runtime port
- **THEN** the standard identifies the injected child environment as
  authoritative for `pm run`
- **AND** does not instruct PM to rewrite `.env`
