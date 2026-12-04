## Decisions

1. **One owner:** the PM daemon accepts JSON over `control.sock` (0600). Lifecycle
   commands are never exposed on the HTTP proxy. One daemon-owner flock prevents
   concurrent owners; startup uses a separate serialization lock.
2. **Latest admission wins:** a durable monotonic generation is attached to each
   service/group intent. Admission takes a short ledger mutex; execution takes
   a separate lifecycle mutex. A newer request can supersede a running startup
   while that startup checks readiness. Independent scopes retain their intents.
   Execution is globally serialized for simplicity; slow preparation can delay
   unrelated services, but admission and dashboard reads remain available.
3. **Ownership before signals:** process identity includes PID, OS start time,
   and known process-group member tokens. Legacy leaders require a start-time
   match. A dead leader can be cleaned up using known surviving member identities.
   Unknown listeners and mismatched identities are errors, never guessed kills.
4. **Journal before exec:** a detached internal launcher verifies its daemon and
   admitted generation while holding the service journal lock, records its own
   identity, then execs the command. A delayed launcher from an exited daemon
   cannot execute after recovery. Child exit is reaped by the daemon.
5. **Stop then start:** stop unregisters routes and preserves a stopping journal;
   SIGTERM is followed by bounded SIGKILL escalation and full-group verification.
   Startup preserves the PM allocation and publishes only after TCP readiness.
   Failed replacements remain failed with an error; old versions are not replayed.
6. **Recovery:** interrupted transitions are cleaned up and marked failed. Durable
   requests are not replayed. Verified running services survive daemon restart;
   existing exclusive groups retain their newest recorded running instance.
7. **External ownership:** `external: true` means PM owns an adapter, such as a
   Compose log follower, rather than the underlying listener. Such adapters have
   TCP readiness and preserve the external listener on stop. Group exclusion is
   rejected for these declarations.
8. **State writes:** services and routes hold stable lock files over their entire
   read/modify/write transactions. Port mutations share a ports lock and atomic
   writes. Foreground registry locking remains independent. Read-only views do
   not perform cleanup or mutation.
9. **Environment and identity:** managed command overrides use declared service
   identity and cwd. The caller environment is forwarded over the local socket
   only; neither environment nor override arguments are saved in journals.
   Ordinary builds/tests remain independent foreground invocations.

## Rollout

Build/test both CLI targets and embedded dashboard assets. Atomically replace the
installed binary and restart the daemon. Existing healthy applications stay up;
configured exclusive groups are reconciled. Korion's default selection is API
plus its current Storybook screen, and front/storybook/wireframe share `screen`.
Studio and simulator remain independent. Existing Compose attachment declarations
receive explicit `external: true` metadata.

## Verification

The OS integration harness uses isolated config and OS-selected ephemeral test
ports. It exercises replacement, group switches, cancellation, run/stop races,
readiness failure, unrelated listeners, external adapters, dead leaders,
SIGTERM-resistant children, PID reuse, daemon restarts/crashes, environment
forwarding and managed overrides. UI tests check distinct Korion names and that
transition/failed cards cannot navigate to stale URLs.
