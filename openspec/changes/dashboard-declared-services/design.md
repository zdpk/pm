## Data ownership

Three files already exist and none of them changes shape. What changes is which
one is iterated.

| File | Owns | Role after this change |
|---|---|---|
| `manifest.json` | managed-project membership | membership filter |
| `ports.json` | declared services, kind, env, allocation | **enumeration source** |
| `services.json` | detached process records | runtime join |
| `foreground-processes.json` | live `pm run -- <cmd>` records | runtime join |
| `routes.json` | hostname → upstream | URL join, unchanged |

`DashboardSnapshot` stays what it is today: a derived read model with its own
versioned schema, rebuilt per request from those inputs and persisted nowhere.

### D1 — `ports.json` is the declaration authority, not `.project.yaml`

`.project.yaml` is the origin of service execution, and `ports.json` is the
projection PM already maintains from it at allocation time. Reading the
projection keeps the dashboard off the filesystem: enumerating `.project.yaml`
directly would mean opening one file per managed project on every request to a
loopback endpoint that also serves the SPA. `ports.json` is a single file that
is already loaded to classify port kinds.

The cost is a staleness window: a service added to `.project.yaml` but never
allocated is invisible until the next `pm run` or `pm ports` pass. That is
acceptable and honest — a service with no allocation has no port and cannot be
addressed. It is called out in the spec rather than hidden.

### D2 — Lifecycle state is derived, not stored

```
never_started : declared, no runtime record
running       : runtime record, PID alive
stopped       : runtime record, PID dead
```

`stopped` subsumes what the current code reports as stale liveness for a dead
record. The existing rule that a stale entry must not be counted or linked as
running is preserved verbatim; `stopped` simply becomes the name for it and now
also covers the clean-stop case, where the state is reached by having no record
at all.

No state is written anywhere. Liveness is probed exactly as it is today.

### D3 — Optional runtime fields and the schema bump

`DashboardApp` currently declares `pid: u32`, `started_at: String`, and
`mode: ProcessMode` as required. A declared service that has never run has none
of the three, and inventing sentinel values (`pid: 0`, empty string) would push
the ambiguity into every consumer. They become `Option`, `state` is added, and
`schema_version` becomes `2`.

`upstream_port` is already `Option` and gains a second meaning it can express
honestly: a declared service reports its allocation from `ports.json` even when
nothing listens on it, which is what the port allocation is *for*.

### D4 — Failure isolation

`ports.json` becomes a required input, so its failure modes need an answer that
is not a 500 on a diagnostic surface.

- Unreadable or malformed `ports.json` → fall back to the current
  `services.json`-only enumeration and mark the snapshot degraded. A dashboard
  that shows running processes is strictly better than an error page when the
  user is trying to find out what is running.
- A project in `ports.json` that the manifest no longer manages → excluded, per
  the membership filter.
- A runtime record with no matching declaration (service renamed in
  `.project.yaml` while still running) → **kept and shown**. A live process is
  a fact; dropping it because the declaration moved would hide a real process
  and undo the read-only guarantee's purpose. It reports its runtime kind and
  no allocation.

That last case is why this is a LEFT JOIN in both directions in effect: the
union of declared and observed, never the intersection.

### D5 — Read-only safety

Loading `ports.json` must use a read path that cannot allocate or repair. The
allocation code path has write behaviour that is correct for `pm run` and wrong
here. Verification asserts the file's mtime is unchanged across a request, the
same way the existing dashboard tests assert the process registries are not
rewritten.

## Rejected alternatives

**Retain a tombstone in `services.json` on `pm stop`.** Makes the runtime
registry carry non-runtime facts, and still shows nothing for a project that
has never been started on this machine — which is the majority case after a
fresh `pm sync`. It fixes the inconsistency without fixing the complaint.

**Prune dead records so nothing stale is shown.** Internally consistent, and
strictly worse: it deletes the four cards that currently do carry information
and leaves the user with less. Considered because it is the smallest change
that removes the contradiction; rejected because the contradiction is not the
problem.

**A new `declared-services.json`.** Duplicates `ports.json` and creates a
second thing to keep in sync with `.project.yaml`.

**Enumerate `.project.yaml` per request.** Rejected on the hot-path grounds in
D1. Reconsider if `ports.json` ever stops tracking declarations.

## Operational consequences

- The application list grows to every declared service across managed projects.
  On this machine that is 8 projects rather than the 6 currently rendered, with
  `never_started` entries appearing for the first time. Empty-state copy now
  only applies when no project declares any service.
- The `attention_count` currently derives from stale records. A `never_started`
  service is not an attention state — nothing is wrong with a service you have
  not started — and must not inflate that count.
- The `pm.localhost` page becomes usable as an inventory. That invites a "start
  it from here" request, which is explicitly out of scope; the spec's read-only
  language is left in place so the next change has to argue for it.

## Verification consequences

- The endpoint's contract test must cover a project with an allocation and no
  runtime record, which no fixture exercises today.
- Liveness probing now runs for records that may be absent; the join must not
  probe a PID it does not have.
- A regression test should encode the table in the proposal: same liveness,
  different termination path, identical visibility.
