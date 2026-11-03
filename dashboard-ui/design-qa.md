# Projects dashboard design QA

> **Superseded.** This pass judged the Projects view against concept images
> with a warm-neutral canvas and olive status colours. The dashboard is built
> on the aster design system instead (commit `2dca62a`; see
> `design/claude/pm-dashboard-aster-v1/DELTA.md`): a chroma-zero canvas, ink as
> the accent, and hue only for status. The findings below describe that olive
> direction and were not re-run against the aster build; keep them as the
> record of that pass, not as the current visual reference.

## Evidence

- Source visual truth:
  - `/Users/x/.codex/generated_images/019fa3ff-aa9d-7112-8f7c-27bd4dc1ef22/exec-826df8ef-ebba-4170-9c5f-035ff08a7473.png`
  - `/Users/x/.codex/generated_images/019fa3ff-aa9d-7112-8f7c-27bd4dc1ef22/call_eKrJCWNfMMcbxTGddpodnA7b.png`
- Source pixel dimensions: 1536 × 1024 for both overview and detail.
- Implementation viewport: 1536 × 1024 CSS pixels at device scale factor 1.
- Transient browser-rendered implementation captures inspected during this
  pass (QA evidence, not committed product assets):
  - `/tmp/pm-projects-overview-final.png`
  - `/tmp/pm-projects-detail-final.png`
  - `/tmp/pm-projects-mobile-final.png`
  - `/tmp/pm-projects-detail-mobile-final.png`
- States: populated Projects overview and `personal/pm` project detail.
- Responsive viewport: 390 × 844 CSS pixels.
- Runtime: isolated `pmd` on PM-assigned `FRONTEND_PORT=15532`; stopped after
  verification while retaining the PM port assignment.

## Findings

- No P0, P1, or P2 visual defects were found.
- The implementation preserves the visual direction of the source: warm-neutral
  canvas, olive status language, compact borders, serif page titles, dense
  portfolio scanning, and a quieter two-column detail hierarchy.
- Three P2 findings from the first rendered pass were corrected before sign-off:
  route-focus remains programmatic without drawing a full-width heading
  outline, multi-change task ratios use a bounded two-column scan pattern, and
  Stack and standards follows Product brief before long planning lists on
  mobile.
- Live content is intentionally not pixel-identical to the concept captures:
  project counts, task counts, diagnostics, and timestamps come from the
  versioned runtime DTO.

## Required fidelity surfaces

- Fonts and typography: heading/body contrast and compact metadata hierarchy
  match the source direction at desktop and mobile widths.
- Spacing and layout rhythm: overview controls, dense rows, detail cards, and
  section gaps remain readable without losing portfolio density.
- Colors and visual tokens: existing PM warm-neutral, olive, amber, and red
  tokens clearly separate healthy, degraded, unavailable, and attention states.
- Image quality and asset fidelity: the source screens contain no raster
  content. Existing Lucide UI icons were reused from the dashboard's current
  icon system.
- Copy and content: labels distinguish product, PRD, planning readiness,
  delivery, validation, source freshness, and attention without relying on
  color alone.

## Full-view and focused-region evidence

- Full-view comparison: overview and detail were captured at the source
  viewport; full-page captures were also inspected to cover content below the
  fold.
- Focused regions checked:
  - shell navigation and portfolio summary;
  - overview filters, search, dense table, and attention states;
  - detail metadata strip, product brief, readiness, tasks, and validation;
  - current specs, archived changes, and stack-and-standards;
  - mobile card projection for overview and single-column detail flow.

## Comparison history

- Initial pass: source visuals established layout, density, and tone.
- Implementation pass: populated live routes captured and compared at
  1536 × 1024.
- Responsive pass: both routes inspected at 390 × 844. Document and body scroll
  widths remained exactly 390 pixels, so no page-level horizontal overflow was
  introduced.
- Polish pass: repeated desktop and mobile captures confirmed the focus,
  multi-change density, and mobile information-order fixes without introducing
  overlap or clipping.

## Interaction and runtime checks

- Workspace filtering reduced the result set from 7 to 5.
- Search for `PM` reduced the result set to one and synchronized the hash query.
- Clear filters restored the canonical `#/projects` route.
- Pause changed to a pressed Resume control; Resume restored polling.
- Manual refresh completed and retained a populated portfolio snapshot.
- Project detail, detail back navigation, and Projects ↔ Processes navigation
  all completed successfully.
- Browser warning/error log: empty.

## Follow-up polish

- None required for version 1. Future density changes should preserve the
  separate Planning and Validation semantics and the mobile card projection.

final result: pass
