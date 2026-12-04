# pm project — Config File Management

Centrally manage and sync config files (linters, formatters, Dockerfile, CI/CD, etc.) across projects.

This guide describes PM's **current technical configuration workflow**.
Product identity, PRD pointers, OpenSpec adoption, and the portfolio
dashboard use separate files and are documented in
[Project Planning, Governance, and Portfolio Dashboard](project-planning.md).
Do not add product-planning fields informally to `.project.yaml`: PM reads and
writes that file through strict Rust types, so unknown fields are not preserved
by a typed reserialization.

## Commands

| Command | Alias | Description |
|---------|-------|-------------|
| `pm project init` | `pm p init` | Initialize project with config files |
| `pm project sync` | `pm p sync` | Sync config files to latest version |
| `pm project check` | `pm p check` | Check if config files are outdated |
| `pm project diff` | `pm p diff` | Show diff between local and upstream |
| `pm project update` | `pm p update` | Pull the configured remote config repo; report bundled mode otherwise |
| `pm project add` | `pm p add` | Register project without copying files |
| `pm project list` | `pm p list`, `pm p ls` | List managed projects |
| `pm project gitignore` | `pm p gitignore` | Regenerate or preview the synthesized `.gitignore` |

---

## Supported Languages & Frameworks

### Rust

| Framework | ID | Config Files |
|-----------|----|-------------|
| Axum | `axum` | clippy.toml, rustfmt.toml, `.vscode/*`, Dockerfile, .dockerignore |
| Clap (CLI) | `clap` | clippy.toml, rustfmt.toml, `.vscode/*`, `.github/workflows/release.yml` |

**Auto-detect markers:** `Cargo.toml`
**Framework detection:** scans `Cargo.toml` dependencies for `axum` or `clap`

### TypeScript

| Framework | ID | Config Files |
|-----------|----|-------------|
| Next.js | `nextjs` | .prettierrc, tsconfig.json, `.vscode/*`, next.config.ts, .npmrc, Dockerfile, .dockerignore |
| NestJS | `nestjs` | .prettierrc, tsconfig.json, `.vscode/*`, nest-cli.json, Dockerfile, .dockerignore |

**Auto-detect markers:** `package.json`
**Framework detection:** `next.config.*` → Next.js, `nest-cli.json` → NestJS

### Python

| Framework | ID | Config Files |
|-----------|----|-------------|
| FastAPI | `fastapi` | pyproject.toml, ruff.toml, `.vscode/*`, Dockerfile, .dockerignore |

**Auto-detect markers:** `pyproject.toml`, `requirements.txt`
**Framework detection:** scans `pyproject.toml` dependencies for `fastapi`

### Dart

| Framework | ID | Config Files |
|-----------|----|-------------|
| Flutter | `flutter` | analysis_options.yaml and `.vscode/*`; no Flutter-specific additions are bundled |

**Auto-detect markers:** `pubspec.yaml`
**Framework detection:** scans `pubspec.yaml` for `flutter`

### C

| Framework | ID | Config Files |
|-----------|----|-------------|
| (general) | — | No C-specific config manifest is currently bundled |

**Auto-detect markers:** `Makefile`, `CMakeLists.txt`, `*.c`
**Framework detection:** none

Every stack also receives the shared `.editorconfig` and a synthesized
`.gitignore`. This table follows the checked-in `configs/**/manifest.yaml`
files; it does not promise files that appear only in older design documents.

---

## Shared Config Files

Language-agnostic files are loaded from `configs/shared/`. Root entries in
`configs/shared/manifest.yaml` are always applied. The `--ci`, `--docker`,
`--hooks`, and `--all` flags record `includes` and additionally load a matching
`configs/shared/<include>/` directory when it exists. PM recursively treats
every file in that directory as `managed` and skips any `manifest.yaml`; include
directories do not need their own manifest.

The bundled tree currently contains only `.editorconfig` in the shared
manifest. It does not yet ship shared `ci/`, `docker/`, or `hooks/`
subdirectories, so those flags add shared files only when a custom config
repository provides them. Framework manifests can still provide files such as
Dockerfiles and `.dockerignore` independently of `includes`.

`.gitignore` is a separate synthesized output: PM composes embedded
`github/gitignore` templates with framework extras instead of copying it from
`configs/shared/`.

---

## File Strategies

Each config file has a sync strategy declared in the config repo's `manifest.yaml`:

| Strategy | On `init` | On `sync` | Use case |
|----------|-----------|-----------|----------|
| **managed** | Copy from config repo | Overwrite completely | Files that must stay identical across projects (rustfmt.toml, .editorconfig) |
| **merged** | Copy from config repo | Append missing non-empty lines only | Files with project-specific additions (`.vscode/settings.json`, `.vscode/extensions.json`) |
| **template** | Copy only when missing | Skip (never touched) | Files expected to diverge (Dockerfile, tsconfig.json, pyproject.toml) |

---

## Per-Project Config: `.project.yaml`

Created by `pm project init` or `pm project add` in the project root:

```yaml
language: rust
framework: axum
config_version: a3f2b1c
includes:
  - ci
  - docker

services:
  back:
    language: rust
    framework: axum
    dir: .
    dev_cmd: cargo run
    port_kind: backend
    primary: true
```

| Field | Description |
|-------|-------------|
| `language` | Language ID (rust, ts, python, dart, c) |
| `framework` | Framework ID (axum, clap, nextjs, etc.) or omitted |
| `config_version` | Seven-character Git HEAD when the source is inside a Git repository; `bundled` for a standalone bundled tree |
| `includes` | Selected extras: ci, docker, hooks |
| `default_services` | Optional service ID list selected by bare `pm run`; absent selects all |
| `services` | Optional map of service IDs to typed service definitions used by orchestrator-mode `pm run` |

Each service supports:

| Field | Required | Description |
|-------|----------|-------------|
| `dir` | no | Working directory relative to the project root; defaults to `.` |
| `dev_cmd` | no | Command to spawn; inferred from a known framework when omitted |
| `port_kind` | no | `frontend`, `backend`, or `infra`; inferred from a known framework when omitted |
| `framework` | no | Service-level framework override; otherwise uses the project framework |
| `language` | no | Service-level language override used by the planning portfolio; otherwise uses the project language |
| `exclusive_group` | no | Project-local group whose members replace one another; at most one selected member |
| `start_timeout_secs` | no | TCP readiness timeout, default 120 seconds |
| `external` | no | Attach to an externally managed listener; PM owns only the adapter process, default false |
| `primary` | no | Typed presentation hint for the primary service; omitted when no preference is recorded |
| `path` | no | Reserved for a later path-routing phase; currently parsed but ignored |

All service fields are optional, but resolving a service fails when PM cannot
derive both `dev_cmd` and `port_kind`. `language` and `primary` are now typed and
round-trip safely through PM's `.project.yaml` serializer. The public planning
projection still excludes `dev_cmd`, reserved `path`, environment values, and
absolute paths.

---

## Bundled and Remote Config Structure

PM ships a canonical `configs/` tree in this repository. A custom remote
configuration repository can use the same structure:

```
configs/
├── manifest.yaml               # Supported languages & frameworks
├── rust/
│   ├── common/
│   │   ├── manifest.yaml       # File strategies
│   │   ├── clippy.toml
│   │   └── rustfmt.toml
│   └── axum/
│       ├── manifest.yaml
│       └── Dockerfile
├── ts/
│   ├── common/
│   │   ├── manifest.yaml
│   │   ├── .prettierrc
│   │   └── tsconfig.json
│   └── nextjs/
│       ├── manifest.yaml
│       ├── next.config.ts
│       └── Dockerfile
├── python/
│   └── ...
├── dart/
│   └── ...
└── shared/
    ├── manifest.yaml
    └── .editorconfig
```

The abbreviated tree above shows the current layout, not every file. The root
manifest recognizes language ID `c`, but the checked-in bundle does not yet
contain a `configs/c/` directory, so C currently receives only shared and
synthesized files.

### Root `manifest.yaml`

```yaml
meta:
  version: 1

languages:
  - id: rust
    name: Rust
    markers: [Cargo.toml]
    frameworks: [axum, clap]
  - id: ts
    name: TypeScript
    markers: [package.json]
    frameworks: [nextjs, nestjs]
  - id: python
    name: Python
    markers: [pyproject.toml, requirements.txt]
    frameworks: [fastapi]
  - id: dart
    name: Dart
    markers: [pubspec.yaml]
    frameworks: [flutter]
  - id: c
    name: C
    markers: [Makefile, CMakeLists.txt, "*.c"]
    frameworks: []
```

### Per-directory `manifest.yaml`

For example, `configs/rust/common/manifest.yaml` currently declares:

```yaml
files:
  - path: rustfmt.toml
    strategy: managed
  - path: clippy.toml
    strategy: managed
  - path: .vscode/settings.json
    strategy: merged
  - path: .vscode/extensions.json
    strategy: merged
```

Framework manifests separately declare their template outputs, such as an Axum
Dockerfile.

---

## Setup

By default, PM searches for a bundled `configs/manifest.yaml` near the running
executable and then at `./configs` relative to the current directory. No
`config_repo` setting is required when that bundled tree is available.

To override it, add a remote config repository to the active PM `config.json`
(normally `~/.config/pm/config.json`):

```json
{
  "config_repo": {
    "url": "https://github.com/your-user/proj-config.git",
    "cache_dir": "~/.config/pm/config-repo"
  }
}
```

Then fetch the config repo:

```bash
pm project update
```

When no remote is configured, `pm project update` reports that bundled configs
are in use and performs no network operation. A standalone released binary
still needs a discoverable `configs/` tree unless a remote is configured; the
release packaging contract is an explicitly tracked prerequisite in
[the planning guide](project-planning.md#current-known-drift).

---

## Usage Examples

### Initialize a new project (interactive)

```bash
cd ~/ws/default/my-api
pm project init
```

### Initialize (non-interactive)

```bash
pm project init -l rust -f axum --all -y
pm project init -l ts -f nextjs --ci --docker -y
```

### Check all projects

```bash
pm project check --all
```

```
✗ my-api (rust/axum) — outdated (3 files changed)
  - clippy.toml
  - Dockerfile
  - .github/workflows/ci.yml
✓ my-frontend (ts/nextjs) — up to date
```

### Sync current project

```bash
pm project sync
pm project sync --dry-run    # preview only
```

### Sync all projects

```bash
pm project sync --all
```

### View diff

```bash
pm project diff
```

### List managed projects

```bash
pm project list
```

```
NAME             STACK            PATH                             CONFIG
my-api           rust/axum        ~/ws/default/my-api              a3f2b1c
my-frontend      ts/nextjs        ~/ws/default/my-frontend         d4e5f6g
```

---

## CLI Reference

### `pm project init`

```
pm project init [OPTIONS]

Options:
  -l, --language <LANG>     Language: rust, ts, python, dart, c
  -f, --framework <FW>      Framework: axum, clap, nextjs, nestjs, fastapi, flutter
      --ci                  Include CI/CD workflows
      --docker              Include Dockerfile
      --hooks               Include pre-commit hooks
      --all                 Include everything (ci + docker + hooks)
  -y, --no-interactive      Skip all prompts
      --no-services         Do not create the framework's default services entry
```

### `pm project sync`

```
pm project sync [OPTIONS]

Options:
      --all       Sync all registered projects
      --dry-run   Preview changes without applying
```

### `pm project check`

```
pm project check [OPTIONS]

Options:
      --all       Check all registered projects
```

### `pm project diff`

```
pm project diff
```

### `pm project update`

```
pm project update
```

### `pm project add`

```
pm project add [OPTIONS]

Options:
  -l, --language <LANG>     Language
  -f, --framework <FW>      Framework
```

### `pm project list`

```
pm project list
```

### `pm project gitignore`

```text
pm project gitignore [OPTIONS]

Options:
      --diff                    Preview a unified diff without writing
      --categories <CATEGORIES> Override auto-detected comma-separated categories
```

Without flags, the command derives categories from `.project.yaml` and updates
only the fenced PM-managed block. User content outside that block is preserved.
