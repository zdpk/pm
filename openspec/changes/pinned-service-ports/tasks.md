## 1. Command surface (`src/cli.rs`, `src/commands/ports.rs`)

- [x] 1.1 `PortsCommand::Set { port, project, service }` following the `[project] --service` grammar of `lock`.
- [x] 1.2 Dispatch under the ports registry lock like the other mutating subcommands.

## 2. Pinning (`src/commands/ports.rs`)

- [x] 2.1 Kind from the existing allocation, else from `.project.yaml` via `resolve_service_defaults`; fail listing declared services otherwise (Scenario: an undeclared service is refused).
- [x] 2.2 `check_pin`: refuse 0, shared kinds, shared ports, and another service's port; note out-of-range and privileged ports (Scenario: a port another service holds is refused).
- [x] 2.3 Refuse a bound port unless it is the service's own current allocation; write with `locked: true`; report a running service's current port and the `pm run` that moves it (Scenario: a running service keeps its port until restarted).
- [x] 2.4 Tests for every `check_pin` outcome.

## 3. Documentation

- [x] 3.1 README: `pm ports set` in the command block, when a pin is needed and when the route or Tailnet address makes it unnecessary.

## 4. Final verification

- [x] 4.1 `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (429 passed).
- [x] 4.2 Manual: pin `personal/pm/front` to 3000, see the out-of-range note and `locked: yes` in `pm ports list`, and confirm `assign --force` and `repair` leave it; see the refusals for an allocated port, a bound port, the shared Postgres port, port 0, and an undeclared service on a project with and without `.project.yaml`; restore the original allocation and lock.
- [ ] 4.3 Manual: the `declared_kind` success branch — pinning a service declared in `.project.yaml` with no `ports.json` entry. Not done: every declared service on this machine is already allocated, so the branch had no real target. Its failure branch is verified above, and the kind resolution it calls is the one `pm run` uses.
- [x] 4.4 `openspec validate pinned-service-ports --strict`.
