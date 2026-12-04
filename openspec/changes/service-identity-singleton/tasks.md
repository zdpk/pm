## 1. Ownership and intent ordering

- [x] 1.1 Add the single-owner Unix lifecycle endpoint and durable generations.
- [x] 1.2 Route managed run/stop and service command overrides through the daemon.
- [x] 1.3 Add defaults, exclusive groups, readiness timeout and external adapters.
- [x] 1.4 Journal child identity before exec and reject superseded launchers.
- [x] 1.5 Verify ownership, stop full groups, and preserve failure diagnostics.
- [x] 1.6 Reconcile interrupted launches and exclusive groups on daemon recovery.
- [x] 1.7 Lock registry transactions and atomically replace port state.

## 2. Presentation and configuration

- [x] 2.1 Distinguish Korion services and render lifecycle transitions.
- [x] 2.2 Configure the Korion screen group and default API/Storybook selection.
- [x] 2.3 Preserve existing external Compose ownership with explicit metadata.
- [x] 2.4 Document changed run semantics, migration and operational boundaries.

## 3. Verification and rollout

- [x] 3.1 Pass native unit tests and OS lifecycle integration tests.
- [x] 3.2 Pass dashboard tests, lint/build and rendered UI verification.
- [x] 3.3 Validate documentation and OpenSpec artifacts.
- [x] 3.4 Install the verified binary, restart the daemon and verify Korion's group and ports.
