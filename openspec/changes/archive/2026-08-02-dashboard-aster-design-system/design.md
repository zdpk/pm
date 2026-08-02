## Context

The dashboard is a React SPA whose build output is embedded in `pm` and `pmd`
by `include_bytes!` and served by the loopback proxy. It has no server of its
own, no second port, and no build step at runtime. Any design-system decision is
therefore also a decision about binary contents and about what the proxy's
response headers must permit.

## Data ownership and trust boundaries

Nothing here moves authority. `services.json`, `ports.json`, `routes.json`,
`manifest.json`, `.project.yaml`, and `.pm/product.yaml` remain the sources of
truth, and the dashboard remains a read-only projection of the versioned
`/api/dashboard` and `/api/projects` read models. This change touches
presentation only; no DTO field was added, removed, or reinterpreted.

The one new piece of client-owned state is the theme override. It lives in
`localStorage` under `pm-theme` and is mirrored to `data-theme` on the document
element. It is deliberately not sent to the server, not persisted in PM state,
and not readable by the proxy: a rendering preference is not project state.

## Decision 1 — theming is `color-scheme`, not a class

aster's tokens are `light-dark()` pairs. `light-dark()` resolves against the
computed `color-scheme` at the point of *use*, not of declaration, so following
the operating system requires no class, no listener, and no JavaScript, and
flipping `color-scheme` on any subtree re-resolves every token beneath it —
including borders, whose alpha derives from the ink channel.

`system` is therefore the absence of an override, and selecting it *removes*
`data-theme`. Storing a literal `"system"` on the element would be a third state
that CSS would then have to ignore.

**Consequence.** A reader who pins a theme different from their OS may see one
frame of the OS theme on reload — see Decision 3 for why that is accepted rather
than eliminated.

## Decision 2 — hue is reserved for status, and shape carries certainty

Derived states sort into four buckets. aster ships four badge treatments and
they map one to one, so this migration introduces no colour token.

| bucket | treatment | rationale |
| --- | --- | --- |
| positive | `as-badge--ok` | status green |
| negative | `as-badge--danger` | status red — reserved for actually broken |
| neutral | `as-badge` | hairline, no hue |
| unclassified | `as-badge--tentative` | warn ink, **no fill**, dashed hairline |

The fourth row is the behavioural change. Previously it was a filled amber chip,
which made an unrecognised state the loudest thing in a row and gave it the same
shape as a genuine warning. It keeps the warn hue — inventing a fifth colour
would defeat the purpose — but drops the fill and dashes the border, so
"not established" and "warning" are separated by border style rather than tone.

**Rejected:** a distinct neutral-blue for unclassified. It would have restored
the colour-means-something rule only by breaking chroma zero, and blue is
already spoken for by link underlines.

## Decision 3 — the CSP is not relaxed for a cosmetic win

The dashboard is served under `default-src 'none'` with no `'unsafe-inline'`,
and a test asserts that. Two consequences fell out of adopting CDN typography:

1. `style-src 'self'` blocked the font stylesheet and, because `font-src` has no
   fallback under `default-src 'none'`, the font files too. Both origins are now
   named explicitly. They are the only third parties the policy admits.
2. An inline `<script>` restoring the pinned theme before first paint was
   blocked. Rather than add `'unsafe-inline'` or a brittle hash that must track
   an HTML file's bytes, the restore moved into the bundle
   (`theme-store.ts#restoreTheme`, called before the first render).

**Failure isolation.** When the font origins are unreachable — offline, or a
stricter downstream policy — the browser falls back through aster's font stacks
to system faces. Typography changes; nothing becomes unstyled or unreadable.

## Decision 4 — the overview bounds per-change chips

`project-planning-dashboard` requires exact change task ratios on the overview.
Rendering one chip per change satisfies that literally and fails it practically:
a live project in this portfolio carries fifteen open changes, and fifteen
stacked chips make a single row roughly four hundred pixels tall, which
destroys the scanning property the table exists for.

The overview now shows the first three chips and an explicit `+N more`. The
total count remains exact and stated above the chips; every ratio shown is
exact; and the project's own page lists every change. The bound trades
completeness on a summary view for the density that makes it a summary.

**Rejected:** a two-column dense grid (the previous behaviour above one change).
At fifteen changes it is still eight rows tall, so it postpones the problem
rather than deciding it.

## Decision 5 — one CSS file, shared by the app and the design artifact

`src/styles/pm-aster.css` is layout only and declares no colour; it references
aster tokens exclusively. That is what makes the contrast argument transitive:
aster verifies forty-four ink-on-surface combinations in both themes, and this
file cannot introduce a forty-fifth.

The Claude Design bundle's `screens/pm-aster.css` is a build-time copy of that
same file rather than a parallel mockup stylesheet, so a card and the screen it
documents cannot disagree about layout.

**Consequence.** The frame renderer in `scripts/design/` is still a second
implementation of the *markup*, and it drifted twice — dropping `route_mismatch`
and rendering empty `<ul>`s where the app renders empty states. Both are fixed
by importing the app's own helpers, and the general mitigation is that every
reachable screen state now has a frame, so drift is visible.

## Verification consequences

- Contrast: no new combinations to verify, by construction (Decision 5).
- The CSP additions are asserted in `dashboard.rs` tests, so a future policy
  edit that drops the font origins fails the suite rather than silently
  degrading typography.
- The theme store and the select are covered by unit tests; the select's
  keyboard path, outside-pointer dismissal, and focus return are explicit cases
  because they are the behaviours a native `<select>` used to provide for free.
- Every reachable screen state has a measured frame at desktop 1440 and mobile
  390 in both themes, with a horizontal-overflow check.
