## Why

Some addresses are registered outside PM and must not move: an OAuth redirect
URI in a provider console, a webhook target, a mobile app's dev server URL.
Where the provider accepts a hostname, PM's `*.localhost` route or the Tailnet
address is stable whatever the upstream port. Where it accepts only
`localhost:<port>`, the number itself is the contract.

PM already keeps a port once allocated — `pm run` reuses it and refuses to move
it — and `pm ports lock` shields it from repair. What PM cannot do is take a
number the user chose. `pm ports assign` picks one at random within the kind's
range, and the seed includes the clock, so even the same project on another
machine gets a different port. The only way to make a service listen on `3000`
today is to edit `ports.json` by hand, with none of the checks the CLI applies.

## What Changes

Add `pm ports set <port> --service <key> [project]`.

- It SHALL write the given port for the named service in `ports.json` and set
  `locked: true` in the same step.
- It SHALL take the service's kind from its existing allocation, else from its
  `.project.yaml` declaration resolved as `pm run` resolves it, and SHALL fail
  naming the declared services when neither exists.
- It SHALL refuse port `0`, a shared kind, the shared Postgres or Redis port,
  a port allocated to any other service, and a port currently bound on
  loopback unless that is the service's own current port.
- It SHALL allow a port outside the kind's range, and a privileged port, and
  SHALL say so.
- It SHALL NOT restart anything. When the service is running on a different
  port it SHALL say which `pm run` moves it; the existing retarget keeps the
  Tailscale mapping on the new port.

## Non-Goals

- No change to how `pm ports assign` chooses, or to the ranges.
- No editing of `.env` files or `.project.yaml`.
- No unpinning verb: `pm ports unlock` already removes the lock, and
  `pm ports assign --force` then re-chooses.

## Affected capabilities

- `local-port-management` — a pinned allocation.
