## Why

PM users now connect to this machine through NordVPN Meshnet. A peer needs the dashboard and PM-managed web frontends to work on the machine's single Meshnet DNS name, including frontends whose development server listens on loopback.

## What Changes

- Add per-machine opt-in through `dev.meshnet_host`. Serve the dashboard on its configured proxy port and managed frontends on their PM-assigned ports.
- **BREAKING** Retire the Tailscale CLI integration and replace Tailnet dashboard addresses with Meshnet HTTP addresses. Keep local routes and offline startup working.
- Keep control-plane, infrastructure and unclassified foreground processes private. An explicit managed service override follows the same publication rules as a declared service.

## Capabilities

### Modified Capabilities

- `local-dev-orchestrator` gains hostname-scoped Meshnet publication for the dashboard and managed frontend services.

## Impact

PM owns its listeners. The system resolver and local Meshnet interface establish the host address. The service, port and route registries continue to own service identity. The dashboard API, embedded UI, CLI and local configuration change together. PM does not administer NordVPN, SSH, TLS certificates or obsolete Tailscale mappings.
