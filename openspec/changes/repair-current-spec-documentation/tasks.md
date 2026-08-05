## 1. Current-spec audit

- [ ] 1.1 Inventory every current capability Purpose, repository path, runtime config path, command name, and relative documentation link.
- [ ] 1.2 Classify each path as checked-in, active-config-relative, schematic, external, or historical and record the narrow check rules (D4).
- [ ] 1.3 Capture a no-diff baseline for `openspec/changes/archive/` before edits (D3).

## 2. Purpose cleanup

- [ ] 2.1 Replace the `local-port-management` placeholder Purpose with its delivered ownership and boundaries (D2).
- [ ] 2.2 Replace the `bundled-templates` placeholder Purpose with its delivered `.gitignore` provenance, synthesis, and project-command scope (D2).
- [ ] 2.3 Review every other current Purpose for placeholder language or claims not backed by current requirements.

## 3. Current path corrections

- [ ] 3.1 Define `<active-config-dir>` in affected current requirements and replace fixed daemon, log, and port registry paths (D1).
- [ ] 3.2 Add documentation-only contract cases for `PM_CONFIG_DIR`, released `pm`, and `pmd` path selection without changing runtime behavior.
- [ ] 3.3 Correct `configs/typescript/nextjs/` to `configs/ts/nextjs/` in the current Next.js requirement (D5).
- [ ] 3.4 Check stable docs for the same current-path defects while leaving explicitly labeled examples and historical documents intact.

## 4. Structure verification

- [ ] 4.1 Add a read-only current-spec check for missing/placeholder Purpose sections and requirements without scenarios.
- [ ] 4.2 Add bounded repository-relative path/link checking with explicit schematic-path classification and actionable line diagnostics.
- [ ] 4.3 Add a guard that fails this cleanup if any file under `openspec/changes/archive/` changes.
- [ ] 4.4 Run the check without requiring an installed OpenSpec executable and wire it into the appropriate documentation CI job.

## 5. Final verification and sequencing

- [ ] 5.1 Run current-spec structure, Markdown link, formatting, and repository diff checks.
- [ ] 5.2 Verify runtime tests still pass and no state/project/release file changed as a consequence of this documentation-only change.
- [ ] 5.3 Archive this cleanup before rebasing `reconcile-axum-next-stack` on the corrected Next.js requirement.
- [ ] 5.4 Confirm archived artifacts are unchanged byte-for-byte and replace temporary work references with stable current-spec links.
