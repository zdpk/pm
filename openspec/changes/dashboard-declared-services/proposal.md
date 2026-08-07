## Why

The process view answers "what did PM start and not lose track of", but users
read it as "what does PM manage". Those two sets diverge, and the axis they
diverge on is not one anybody reasons about: **how a service happened to end.**

Observed on a machine with nine registry entries:

| service | PID alive | in `services.json` | on the dashboard |
|---|---|---|---|
| `personal/social-manager/back` | yes | yes | Running row |
| `personal/i-learn/front` | no | yes | Stopped card |
| `personal/x/front` | no | yes | Stopped card |
| `prod/korion/front` | no | yes | Stopped card |
| `prod/topclass/front` | no | yes | Stopped card |
| `personal/social-manager/front` | no | **no** | **absent** |

Every frontend in that table is dead. Five are visible; one is not. The only
difference is that `social-manager/front` was ended with `pm stop`, which
removes the entry from `services.json` and `routes.json` by design
(`src/commands/stop.rs`), while the others were left to die with the daemon and
kept a stale record. A user who stops a service cleanly is punished with
invisibility; a user whose service crashed is rewarded with a card.

The consequence is worse than an inconsistency. A project that has not been
started since its last clean stop has no entry at all, so the process view
cannot answer the question people actually open it with — *which of my
applications is up, and which is not?* Today the honest answer for a stopped
project is indistinguishable from "PM has never heard of this".

This is not a data gap. `ports.json` already records every declared service for
every managed project, independent of whether anything runs:

```json
"personal/social-manager": {
  "services": {
    "front":  { "kind": "frontend", "env": "FRONTEND_PORT",    "port": 17790, "locked": true },
    "back":   { "kind": "backend",  "env": "APP_PORT",         "port": 29202 },
    "infra":  { "kind": "infra",    "env": "LOCAL_INFRA_PORT", "port": 46011 }
  }
}
```

`front` is right there, with its kind and its allocation, while the dashboard
shows nothing. The dashboard reads `ports.json` only to *classify* an entry it
already found in `services.json`. The omission is a join direction, not missing
data.

## What Changes

Enumerate the process view from **declared services** and attach runtime facts,
rather than enumerating from runtime records and discarding everything else.

- `GET /api/dashboard` SHALL enumerate services from `ports.json`, scoped to
  projects the manifest still manages, and LEFT JOIN `services.json` and
  `foreground-processes.json` for PID, start time, and mode.
- Each entry SHALL carry an explicit lifecycle state. Absence of a runtime
  record becomes `never_started` — a statement — instead of absence from the
  response.
- `pid`, `started_at`, and `mode` become optional in the payload, because a
  declared service that has never run has none of them. This is a breaking
  change to a versioned contract, so `schema_version` goes `1` → `2`.
- Frontend cards render for every declared frontend. A card for a service with
  no live route is the existing "unavailable" presentation, which already
  exists for live-but-unrouted frontends; it is reused rather than invented.
- Infrastructure ports stay out of the application list, unchanged.

Current behaviour, for contrast: an entry exists if and only if a process
registry holds a record for it, whatever that record's liveness.

## Non-Goals

- **No start or stop control from the browser.** The dashboard stays read-only.
  Adding a mutation surface to a loopback daemon is a separate change with its
  own authorization and CSRF design, and this one deliberately does not open
  that door.
- **No change to `pm stop`.** Removing the runtime record is correct; the
  record describes a process, and the process is gone. The fix belongs in what
  the dashboard enumerates, not in what the registry retains.
- No new persisted file and no new state. Every input already exists on disk.
- No change to CSP, colour-scheme handling, illustration rules, or the
  Projects tab.

## Affected Capabilities

- `local-dev-orchestrator` — **modified**. The dashboard visibility rule and
  the `/api/dashboard` schema both change.
- `local-port-management` — read-only consumer relationship. `ports.json`
  becomes a required input to the dashboard rather than an optional classifier.
  No requirement of that capability changes, but the coupling is now load
  bearing and is named here so it is not weakened silently.
- `project-planning-dashboard` — untouched. The Projects tab already lists
  `social-manager` correctly from the manifest, which is the precedent this
  change applies to the Processes tab.

## Source-of-Truth and Compatibility Boundaries

- **`ports.json` is the declaration authority** for which services a project
  has and what kind each is. It is already derived from `.project.yaml` at
  allocation time, which keeps `.project.yaml` the origin of service execution
  without putting a per-request disk walk on the dashboard's hot path.
- **`services.json` and `foreground-processes.json` remain runtime observation
  only.** They gain no new role and no new field.
- **The dashboard remains a derived read model.** The existing prohibition on
  rewriting either registry as a side effect extends unchanged to `ports.json`:
  reading it MUST NOT allocate, repair, or normalize anything.
- **`GET /api/dashboard` v1 → v2.** The embedded SPA ships inside the same
  binary, so client and server version together; the bump exists because the
  endpoint is documented as versioned and an external reader could exist.
- A project present in `ports.json` but no longer in the manifest is not
  managed and SHALL NOT appear, so removing a project still removes it from the
  dashboard.
