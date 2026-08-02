/**
 * Theme selection state.
 *
 * aster's tokens are `light-dark()` pairs resolved against `color-scheme`, so
 * following the OS needs no JavaScript at all — that is the default, and it is
 * what `system` restores by *removing* the attribute. The only thing this
 * module adds is an override, which is one `data-theme` on <html>.
 *
 * There is deliberately no context and no provider. One attribute on the
 * document element is the entire state, the CSS reads it directly, and no
 * component below the shell needs to know which theme is active.
 */
export type ThemeChoice = 'system' | 'light' | 'dark'

export const THEME_STORAGE_KEY = 'pm-theme'

export function readStoredChoice(): ThemeChoice {
  try {
    const stored = window.localStorage.getItem(THEME_STORAGE_KEY)
    return stored === 'light' || stored === 'dark' ? stored : 'system'
  } catch {
    // Private browsing and file:// origins both throw here. Following the OS is
    // the correct fallback, not an error worth surfacing.
    return 'system'
  }
}

export function applyChoice(choice: ThemeChoice) {
  if (choice === 'system') {
    delete document.documentElement.dataset.theme
  } else {
    document.documentElement.dataset.theme = choice
  }
}

export function storeChoice(choice: ThemeChoice) {
  try {
    if (choice === 'system') {
      window.localStorage.removeItem(THEME_STORAGE_KEY)
    } else {
      window.localStorage.setItem(THEME_STORAGE_KEY, choice)
    }
  } catch {
    // The choice still applies for this session; it just will not survive a
    // reload. Nothing here is worth interrupting the user for.
  }
}

/**
 * Applies the stored choice before React renders.
 *
 * An inline <script> in index.html is the only way to beat first paint, but the
 * PM proxy serves the dashboard under `script-src 'self'` with no
 * `'unsafe-inline'`, and relaxing that for a cosmetic win is the wrong trade.
 * Running it here instead means a reader who has pinned a theme *different from
 * their OS* may see one frame of the OS theme on reload. Nobody on `system`
 * (the default) ever does.
 */
export function restoreTheme() {
  applyChoice(readStoredChoice())
}
