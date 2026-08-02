## 1. Design first

- [x] 1.1 Build the Claude Design artifact before production UI code: boards for the vocabulary PM adds on top of aster, frames for every reachable screen state (D5).
- [x] 1.2 Type the frame fixtures against the real DTOs and route labels through the app's own display helpers, so a frame cannot show a state or string the app cannot produce.
- [x] 1.3 Measure every card at its own declared width; a 390px frame measured in a 1440px window reports the desktop layout's height.
- [x] 1.4 Record the artifact, its uncovered states, and the change list in `dashboard-ui/docs/design-sync/pm-dashboard-aster-2026-08-02.md` and the bundle's `DELTA.md`.
- [x] 1.5 Obtain the user approval receipt before treating the design as settled.

## 2. Design system migration

- [x] 2.1 Add `aster` as a file dependency and remove `tailwindcss`, `@tailwindcss/vite`, `shadcn`, `@base-ui/react`, `class-variance-authority`, `clsx`, `tailwind-merge`, `tw-animate-css`.
- [x] 2.2 Reduce `src/index.css` to a layer order plus two imports; delete `src/components/ui/`, `src/lib/utils.ts`, and `components.json`.
- [x] 2.3 Add `src/styles/pm-aster.css` as a layout-only layer that declares no colour and references tokens only (D5).
- [x] 2.4 Rebuild the four screens on aster components, keeping routing, polling, and DTO handling untouched.

## 3. Theming

- [x] 3.1 Replace the `.dark` class variant with `light-dark()` resolved against `color-scheme` (D1).
- [x] 3.2 Add the shell theme control where `system` removes `data-theme` rather than storing a third value (D1).
- [x] 3.3 Restore a pinned theme from the bundle before the first render, not from an inline script (D3).
- [x] 3.4 Cover the store's apply, persist, restore, and invalid-value paths with tests.

## 4. Semantics

- [x] 4.1 Map the four derived-state buckets onto aster's four badge treatments with no new colour token (D2).
- [x] 4.2 Give the unclassified bucket a dashed hairline and no fill so shape, not tone, separates it from a warning (D2).
- [x] 4.3 Show diagnostic codes verbatim and monospaced so repeats group across projects.
- [x] 4.4 Bound overview chips to three with an exact overflow count and keep the total exact (D4).

## 5. Controls

- [x] 5.1 Replace the native `<select>` filters with aster's select, showing label, value, and facet count in one trigger.
- [x] 5.2 Handle keyboard navigation, Escape, outside-pointer dismissal, and focus return, and test each.
- [x] 5.3 Keep the shell's pause and refresh names accessible at 390px by hiding the label visually rather than removing it.

## 6. Transport

- [x] 6.1 Admit `fonts.googleapis.com` in `style-src` and `fonts.gstatic.com` in `font-src`; admit nothing else (D3).
- [x] 6.2 Assert both origins and the continued absence of `'unsafe-inline'` in the dashboard response tests.
- [x] 6.3 Confirm the offline path degrades to system faces rather than to unstyled text (D3).

## 7. Verification

- [x] 7.1 Keep the existing dashboard suite passing, updating only assertions that this change deliberately altered, and record each with its reason.
- [x] 7.2 Re-measure every card for horizontal overflow at both viewports.
- [x] 7.3 Verify against the running daemon with real portfolio data, not fixtures, and read the browser console.
- [x] 7.4 Reconcile the frame renderer with the app wherever live verification exposed a divergence (D5).
- [x] 7.5 Record measured bundle sizes before and after.
- [x] 7.6 Update `local-dev-orchestrator` and `project-planning-dashboard` so no shipped requirement describes the removed stack.
