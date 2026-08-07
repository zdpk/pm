.PHONY: dev release install install-dev install-skills-plugin clean test check fmt \
	docs-verify governance-verify markdown-links-check markdown-links-test \
	openspec-install openspec-verify dashboard-install \
	dashboard-build dashboard-test dashboard-lint dashboard-verify

# Development build (debug)
dev: dashboard-build
	cargo build --bin pm
	cargo build --bin pmd

# Release build (optimized)
release: dashboard-build
	cargo build --release --bin pm
	cargo build --release --bin pmd

# Where installed binaries go. cargo places them in $(PM_INSTALL_ROOT)/bin, so
# the default is ~/.local/bin: it is on PATH out of the box on the platforms PM
# supports, while ~/.cargo/bin is only there if the user's shell profile adds
# it. Installing somewhere absent from PATH silently leaves the old binary in
# charge. Override with `make install PM_INSTALL_ROOT=$$HOME/.cargo`.
PM_INSTALL_ROOT ?= $(HOME)/.local

# Install pmd to $(PM_INSTALL_ROOT)/bin
install-dev: dashboard-build
	cargo install --path . --bin pmd --force --root $(PM_INSTALL_ROOT)

# Install pm to $(PM_INSTALL_ROOT)/bin
install: dashboard-build
	cargo install --path . --bin pm --force --root $(PM_INSTALL_ROOT)

# Install the bundled skills plugin into the active PM config directory
install-skills-plugin:
	./scripts/install-skills-plugin.sh

# Install dashboard dependencies
dashboard-install:
	pnpm --dir dashboard-ui install --frozen-lockfile

# Build the embedded shadcn dashboard assets
dashboard-build: dashboard-install
	pnpm --dir dashboard-ui build

# Run dashboard component tests
dashboard-test: dashboard-install
	pnpm --dir dashboard-ui test

# Run dashboard lints
dashboard-lint: dashboard-install
	pnpm --dir dashboard-ui lint

# Verify committed dashboard assets match the source
dashboard-verify: governance-verify dashboard-test dashboard-lint
	./scripts/verify-dashboard-dist.sh

# Verify repository-owned Markdown links without network access
markdown-links-check:
	python3 scripts/check_markdown_links.py

# Test the repository-local Markdown link checker
markdown-links-test:
	python3 -m unittest discover -s scripts/tests -p 'test_*.py'

# Run documentation checks used by local and CI verification
docs-verify: markdown-links-test markdown-links-check

# Install the pinned repository-governance CLI without global state
openspec-install:
	CI=1 pnpm install --frozen-lockfile

# Validate every current spec and active OpenSpec change with the pinned CLI
openspec-verify: openspec-install
	test "$$(pnpm --silent exec openspec --version)" = "1.6.0"
	CI=1 OPENSPEC_TELEMETRY=0 DO_NOT_TRACK=1 OPENSPEC_CONCURRENCY=1 pnpm --silent run openspec:check

# Run repository documentation and OpenSpec governance checks
governance-verify: docs-verify openspec-verify

# Run all tests
test: governance-verify dashboard-test
	cargo test

# Check without building
check:
	cargo check

# Format code
fmt:
	cargo fmt

# Clean build artifacts
clean:
	cargo clean

# Run clippy lints
lint:
	cargo clippy -- -D warnings
