## Context

Each device has one Meshnet DNS hostname. PM already assigns each managed frontend a unique TCP port and supervises its loopback upstream. Existing services include Docker-published loopback ports and framework servers that validate the HTTP Host.

## Goals / Non-Goals

Serve the dashboard and managed frontends through one exact machine name. Shared infrastructure, daemon administration and arbitrary foreground commands retain their existing scope.

## Decisions

- Configure an exact local `.nord` name per machine. Resolve its IPv4 Meshnet address in the shared address range and bind specifically to that address. The kernel must accept the bind. Never bind a wildcard or substitute the peer's hostname.
- Run the Meshnet listeners in the existing daemon. The dashboard uses the proxy port. Each managed frontend uses its current PM runtime port. Validate the HTTP authority on the Meshnet listener and forward to the loopback upstream, preserving upgrade support. Reuse the current local dashboard Host and lifecycle checks.
- Derive publications from live registered services, routes and frontend allocations. Lose a publication on stop or registry failure. Reconcile on startup, service changes and network recovery. The starting CLI waits for service recovery and checks that its child is still running while it waits. A bind conflict affects that publication only. Status reports successful listeners. The dashboard selects the frontend address for the viewing device, since a host may not be able to connect to its own Meshnet IP.
- Ignore obsolete auto-serve settings. An absent Meshnet setting keeps older installations local. Retire the Tailscale command and its daemon queries. Existing external provider state belongs to its owner.
- Treat Meshnet as the network transport. HTTP origins have distinct ports, so validate the dashboard authority on remote writes. Framework-specific browser origin policy remains with the project.

## Risks / Trade-offs

A wildcard-bound application may occupy its own Meshnet port. Report the conflict and recommend its existing loopback upstream convention. Meshnet permissions and the host firewall determine inbound peer access. HTTP on Meshnet does not give web applications an HTTPS secure context.

## Migration Plan

Set `dev.meshnet_host` on the publishing machine, install the updated embedded dashboard and binary, and restart the PM daemon. Existing managed applications can be discovered without restarting them. Remove the setting and restart to return to local access.
