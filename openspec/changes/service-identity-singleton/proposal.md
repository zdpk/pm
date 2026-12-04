## Why

Korion declares multiple screen services and the dashboard labelled most of them
`korion`. Separately, independently spawning CLIs could race, lose registry
updates, or leave a child alive after the leader exited. The desired policy is
that the latest admitted managed run replaces the previous execution, with one
running service per explicitly configured role group.

## What Changes

- A mode-0600 Unix socket sends managed run/stop requests to the sole daemon.
- Ordered service/group intents supersede older work, including startup.
- `default_services`, `exclusive_group`, `start_timeout_secs`, and `external`
  define selection, replacement, TCP readiness and external-server adapters.
- Launchers journal PID/start identity before exec. Stop verifies ownership and
  waits for all process-group members. Failed starts are cleaned up, not rolled back.
- Registries use real read/modify/write locks and atomic replacement.
- Dashboard labels distinguish screens and show lifecycle transitions/failures.
- `--service` command overrides share the managed path; ordinary foreground
  command execution remains independent.

## Capabilities

### Modified Capabilities

- `local-dev-orchestrator`: latest execution, grouping, ownership, recovery.

## Impact

CLI run semantics change from ensure-running to replace-running. Runtime records
remain backwards readable with defaults; old identities are adopted only when
verified. `.project.yaml` owns service policy, `operations.json` owns accepted
intents, `services.json` owns process facts, and `routes.json` remains derived.
Native children that escape into a separate session and servers managed outside
PM are outside process-group ownership. External adapters explicitly preserve
that boundary. No dependency upgrades or remote execution endpoints are added.
