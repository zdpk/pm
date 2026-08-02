## Why

The embedded dashboard shipped on shadcn/ui with a warm-neutral and olive
palette, and `local-dev-orchestrator` records that implementation choice as a
normative requirement. Three problems followed from it.

The Processes view is the one screen in PM that shows content: each frontend
card carries an embedded risograph illustration. A tinted canvas and an olive
accent compete with that artwork, so the only coloured thing on the page is not
the only meaningful thing on the page.

Colour also carried no consistent meaning. Derived states sort into four
buckets, but the unclassified bucket rendered as a filled amber chip — the
loudest element in a table row, and visually identical to a real warning. A
reader could not tell "this is a warning" from "this is not established".

Dark mode was defined but unreachable. `src/index.css` declared a full `.dark`
token set and nothing in the application ever added that class, so the tokens
were dead weight and the dashboard had no dark rendering at all.

## Decision

Adopt `aster` — a chroma-zero CSS design system already consumed by
`prod/korion` — as the dashboard's design system, and remove Tailwind, shadcn,
and their supporting runtime dependencies.

Hue becomes reserved for status. The accent becomes ink, so the illustrations
are the only chromatic elements on Processes, and a green, red, or amber mark
anywhere in the dashboard always denotes a state.

Theming moves from a `.dark` class to `light-dark()` resolved against
`color-scheme`. Following the operating system then costs no JavaScript, and an
explicit override is one `data-theme` attribute on the document element.

Keeping shadcn and only restyling its tokens was considered and rejected: the
warm palette and the filled-amber state chip are the two things under review,
and both are shadcn defaults that a token override would preserve in spirit
while adding a second vocabulary to maintain.

## What Changes

- Replace the dashboard's design system: remove `tailwindcss`,
  `@tailwindcss/vite`, `shadcn`, `@base-ui/react`, `class-variance-authority`,
  `clsx`, `tailwind-merge`, and `tw-animate-css`; add `aster` as a file
  dependency. Delete `src/components/ui/`, `src/lib/utils.ts`, and
  `components.json`.
- Reduce `src/index.css` from 124 lines of token declarations to a layer order
  and two imports. Add `src/styles/pm-aster.css` for layout only; it declares no
  colour and references tokens exclusively.
- Make dark mode functional and add a three-way shell control where `system`
  means removing the override rather than storing a third value.
- Reserve hue for status. The unclassified state bucket loses its fill and gains
  a dashed hairline, so it is separated from a real warning by shape.
- Replace the native `<select>` filters with aster's select, which can show a
  facet count and a label and value inside one trigger.
- Show diagnostic codes verbatim and monospaced instead of prose-casing them.
- Bound the overview's per-change chips to three with an explicit overflow
  count. A live project carries fifteen open changes, which rendered as a
  four-hundred-pixel table row.
- Admit `fonts.googleapis.com` and `fonts.gstatic.com` in the dashboard's
  Content-Security-Policy. Without them the browser blocks the typography
  silently, and the CSP forbids the inline script that would otherwise restore a
  pinned theme before first paint.

## Non-goals

- Routing, data fetching, polling, and the versioned DTOs are unchanged.
- No new dashboard capability: no sorting, pagination, column selection, or
  multi-select filtering.
- Self-hosted fonts. `vite.config.ts` asserts `dist/` contains exactly three
  files and those three are what the binary embeds; changing that is separate
  work with its own binary-size consequence.

## Affected capabilities

- `local-dev-orchestrator` — the dashboard's implementation technology,
  theming, and transport security headers.
- `project-planning-dashboard` — how per-change task ratios are presented on the
  overview.
