## Why

PM has never worked on Windows, and the tree is full of code pretending
otherwise. Seventeen `#[cfg(not(unix))]` items across eleven files return
errors like:

```rust
#[cfg(not(unix))]
pub fn pid_alive(_pid: u32) -> bool { false }
```

```rust
#[cfg(not(unix))]
fn spawn_detached() -> Result<()> {
    Err(anyhow::anyhow!("daemon spawn requires Unix; Windows is not supported in v0.4.0"))
}
```

These stubs are not a Windows port; they are the shape of one that was never
written. `pid_alive` returning `false` unconditionally would report every
running service as stopped. The orchestrator, the daemon, `pm run`, `pm stop`,
`pm logs`, and `pm link` all refuse outright. What a Windows user would actually
get is a binary that installs, runs `pm list`, and fails at every operation the
tool exists for — discovered one command at a time.

The cost is not only to that hypothetical user. Sixty `#[cfg(unix)]` guards
exist solely to pair with those stubs, and each one tells a reader that a
non-Unix variant is somewhere nearby and worth keeping in mind while changing
the code. Every new signal, lock, or process call has to decide what to do about
a platform nobody builds for or tests on.

The decision was already made in practice. This change states it.

## What Changes

Declare Unix — macOS and Linux — the only supported platform, and delete the
pretence.

- A `compile_error!` under `#[cfg(not(unix))]` at the crate root SHALL fail the
  build on an unsupported platform, with one message, at the earliest point.
- Every `#[cfg(not(unix))]` stub SHALL be removed. Their `#[cfg(unix)]`
  counterparts SHALL lose the now-unconditional guard.
- `PmError::LinkNotSupported` SHALL be removed. It was constructible only from
  the deleted symlink stub and already carried `#[allow(dead_code)]` to silence
  the warning that said so.
- `pm link`'s platform carve-out SHALL be removed from the `project-link`
  capability. A requirement conditioned on running where PM cannot run is not a
  requirement.
- Documentation SHALL stop marking individual commands "Unix-only" and state
  the platform once, for the tool.

Current behaviour, for contrast: the build succeeds on Windows and produces a
binary whose principal commands all return "not supported on this platform".

## Non-Goals

- **No Windows support.** This change does not close a gap; it stops
  advertising one. If Windows support is ever wanted, it is a project with a
  process model, a signalling story, and a test matrix — not a set of stubs.
- **No change to any Unix behaviour.** Removing a guard that is always true on
  the platforms PM builds for cannot alter what runs. The test suite is the
  check on that claim.
- **No removal of `dirs`.** It is still used for `home_dir()` and for locating
  the pre-XDG directory that `xdg-config-directory` migrates.

## Affected Capabilities

- `platform-support` — **added**. No capability said which platforms PM
  supports, which is how seventeen stubs accumulated without anyone owning the
  question.
- `project-link` — **modified**. Its Unix-only requirement is removed as
  redundant; the capability's other requirements are untouched.
- `local-dev-orchestrator` — unchanged. Its text already describes the daemon
  as Unix-only; that becomes a statement about the whole tool rather than about
  one subsystem, and no requirement of it moves.

## Source-of-Truth and Compatibility Boundaries

- **The compiler is the enforcement point.** A `compile_error!` cannot be
  bypassed by a caller who forgot to check, which is the failure mode the stubs
  had — each one had to be found and handled individually.
- **No runtime behaviour changes on a supported platform.** Every removed guard
  evaluated to the kept branch on Unix, so the resulting binary is the one that
  was already being built and tested.
- **No public interface changes.** No command, flag, file format, or schema
  version moves. `PmError::LinkNotSupported` is removed, but nothing outside the
  deleted code could construct it.
- **Release artefacts are unaffected**, because no Windows artefact was ever
  produced.
