## ADDED Requirements

### Requirement: `pm proxy list` terminal process view

The CLI SHALL provide `pm proxy list`, with the alias `pm proxy ls`, which
prints the process view as a table.

The command SHALL project the same joined read model the dashboard serves: the
services declared in `ports.json` for projects the manifest manages, joined with
the live processes in `services.json` and `foreground-processes.json`, with
`routes.json` consulted only to project URLs. The two surfaces SHALL NOT be able
to disagree about which services exist or which are running.

The command SHALL build that read model in process, reading the state files
directly rather than requesting them from the daemon, and SHALL produce its
listing while the daemon is not running. Because addresses cannot be served
without the daemon, the command SHALL report that the daemon is not running
whenever it prints a URL for a running app in that state, rather than leaving
the address to fail silently.

Without `--all`, the command SHALL list only apps whose process is running. A
running process whose route is missing or mismatched SHALL be listed, because a
routing fault is not a liveness fault. With `--all`, or its short form `-a`, the
command SHALL additionally list every declared service that is stopped or has
never been started.

Each listed row SHALL report the qualified `workspace/project/service` name, the
service kind, the PID, the upstream port, a status, and the address to open. The
address SHALL prefer a matching Tailnet URL and fall back to the preferred local
hostname URL, matching the rule the dashboard's application cards follow. A row
whose process is not running SHALL report no PID, because a stale record's PID
identifies a process that has exited and the number may since have been reused.
A value that does not exist SHALL be rendered as an explicit placeholder rather
than an empty cell. Rows SHALL be ordered deterministically.

The listing SHALL state how many apps are running, and when apps are hidden by
the absence of `--all` it SHALL state how many and how to reveal them. When
nothing is listed the command SHALL print an explicit empty state and SHALL exit
successfully.

Running `pm proxy list` SHALL NOT write to `ports.json`, `services.json`,
`foreground-processes.json`, `routes.json`, or `manifest.json`, and SHALL NOT
allocate, repair, or normalize a port as a side effect of reading a declaration.
When `ports.json` cannot be read or parsed, the command SHALL degrade to listing
tracked processes alone and SHALL report the degradation rather than failing.
When `routes.json` cannot be read, the command SHALL list apps without their
URLs rather than failing.

#### Scenario: default output lists what is running

- **GIVEN** `personal/blog/front` is live and routed
- **AND** `personal/blog/back` has a stale record whose process is gone
- **AND** `personal/paper/back` is declared in `ports.json` and has never run
- **WHEN** the user runs `pm proxy list`
- **THEN** only `personal/blog/front` is listed
- **AND** its row reports its kind, PID, upstream port, a running status, and its URL
- **AND** the output states that 2 apps are not running and that `--all` reveals them

#### Scenario: `--all` lists declared services that are not running

- **GIVEN** the same state
- **WHEN** the user runs `pm proxy list --all`
- **THEN** all three services are listed
- **AND** `personal/blog/back` reports a stopped status
- **AND** `personal/paper/back` reports a never-started status together with its allocated port
- **AND** the output states 1 running, 1 stopped, and 1 never started

#### Scenario: a running process with a broken route is not hidden

- **GIVEN** `personal/blog/front` is alive and `routes.json` holds no matching route for it
- **WHEN** the user runs `pm proxy list` without `--all`
- **THEN** the service is listed
- **AND** its status distinguishes a missing route from a route mismatch

#### Scenario: the listing works while the daemon is stopped

- **GIVEN** the daemon is not running
- **AND** `services.json` holds a live record for `personal/blog/front`
- **WHEN** the user runs `pm proxy list`
- **THEN** the command succeeds and lists the service
- **AND** the output states that the daemon is not running and that the printed URLs will not resolve until it is started

#### Scenario: a stale record does not print a reusable PID

- **GIVEN** `services.json` holds a record for `personal/blog/back` with PID 4242
- **AND** no process with that PID belongs to that service
- **WHEN** the user runs `pm proxy list --all`
- **THEN** the row reports a stopped status
- **AND** it reports no PID

#### Scenario: a Tailnet mapping is preferred over the local hostname

- **GIVEN** `personal/blog/front` is live on its upstream port
- **AND** Tailscale Serve maps that port to a Tailnet address
- **WHEN** the user runs `pm proxy list`
- **THEN** the row's address is the Tailnet URL
- **AND** with no such mapping the row's address is the local `*.localhost` route URL

#### Scenario: listing does not mutate PM state

- **GIVEN** `ports.json`, `services.json`, `foreground-processes.json`, `routes.json`, and `manifest.json` on disk
- **WHEN** the user runs `pm proxy list --all`
- **THEN** all five files are byte-identical afterwards

#### Scenario: unreadable port allocations degrade rather than fail

- **GIVEN** `ports.json` cannot be parsed
- **AND** `services.json` holds a live record for `personal/blog/front`
- **WHEN** the user runs `pm proxy list --all`
- **THEN** the command succeeds and lists the tracked process
- **AND** it reports that services which have never run are missing from the listing

#### Scenario: nothing to list is stated explicitly

- **GIVEN** no managed project declares a service and no process is tracked
- **WHEN** the user runs `pm proxy list --all`
- **THEN** the command exits successfully with an explicit empty state
