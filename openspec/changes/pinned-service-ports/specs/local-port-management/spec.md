## ADDED Requirements

### Requirement: `pm ports set` pins a service to a chosen port

The CLI SHALL provide `pm ports set <port> --service <key> [project]`, with the
project resolved as the other `pm ports` subcommands resolve it.

The command SHALL determine the service's kind from its existing entry in
`ports.json`, or else from its `.project.yaml` declaration with the same
default resolution `pm run` applies, and SHALL fail naming the declared
services when the service is neither allocated nor declared.

Before writing, the command SHALL refuse: port `0`; a shared kind (`database`,
`redis`); a port equal to the shared Postgres or Redis port; a port allocated
to any other service of any project, naming that service; and a port that is
bound on `127.0.0.1` at the time, unless it is the service's own current
allocation. It SHALL allow a port outside the kind's configured range and a
port below 1024, and SHALL print a note for each.

On success the command SHALL write the port with `locked: true`, keeping the
kind and its environment variable name, and SHALL print the pinned value. When
the service is running on a different port it SHALL say so and name the
`pm run` invocation that moves it; it SHALL NOT restart the service itself.

#### Scenario: pinning an OAuth redirect port

- **GIVEN** `personal/web/front` is allocated 17790 and not running
- **WHEN** the user runs `pm ports set 3000 --service front web`
- **THEN** `ports.json` records `front` at 3000 with `locked: true`
- **AND** the output notes that 3000 is outside the frontend range
- **AND** `pm ports assign --force web --kind frontend` leaves it at 3000

#### Scenario: a port another service holds is refused

- **GIVEN** `personal/databank/front` is allocated 16765
- **WHEN** the user runs `pm ports set 16765 --service front web`
- **THEN** the command fails naming `personal/databank/front`
- **AND** `ports.json` is unchanged

#### Scenario: a running service keeps its port until restarted

- **GIVEN** `personal/web/front` is running on 17790
- **WHEN** the user runs `pm ports set 3000 --service front web`
- **THEN** the pin is written
- **AND** the output says the service runs on 17790 until `pm run front web`
- **AND** after that restart the service listens on 3000 and any Tailscale Serve handler that proxied 17790 proxies 3000

#### Scenario: an undeclared service is refused

- **GIVEN** `personal/web` declares `front` and `back`
- **WHEN** the user runs `pm ports set 3000 --service admin web`
- **THEN** the command fails listing `back, front`
