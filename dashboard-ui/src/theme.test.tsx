import { cleanup, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, beforeEach, describe, expect, it } from 'vitest'

import { ThemeToggle } from '@/theme'
import { restoreTheme } from '@/theme-store'

describe('ThemeToggle', () => {
  beforeEach(() => {
    window.localStorage.clear()
    delete document.documentElement.dataset.theme
  })

  afterEach(cleanup)

  // `system` is the absence of an override, not a third value written anywhere:
  // aster's light-dark() already follows the OS, so following it costs no state.
  it('starts on system and sets no attribute', () => {
    render(<ThemeToggle />)

    expect(
      screen.getByRole('radio', { name: 'Follow system theme' }),
    ).toBeChecked()
    expect(document.documentElement.dataset.theme).toBeUndefined()
  })

  it('pins a theme on the document element and remembers it', async () => {
    const user = userEvent.setup()
    render(<ThemeToggle />)

    await user.click(screen.getByRole('radio', { name: 'Dark theme' }))

    expect(document.documentElement.dataset.theme).toBe('dark')
    expect(window.localStorage.getItem('pm-theme')).toBe('dark')
    expect(screen.getByRole('radio', { name: 'Dark theme' })).toBeChecked()
  })

  it('returns to the OS preference by removing the override entirely', async () => {
    const user = userEvent.setup()
    render(<ThemeToggle />)

    await user.click(screen.getByRole('radio', { name: 'Light theme' }))
    await user.click(screen.getByRole('radio', { name: 'Follow system theme' }))

    expect(document.documentElement.dataset.theme).toBeUndefined()
    expect(window.localStorage.getItem('pm-theme')).toBeNull()
  })

  it('restores a stored choice on mount', () => {
    window.localStorage.setItem('pm-theme', 'light')

    render(<ThemeToggle />)

    expect(document.documentElement.dataset.theme).toBe('light')
    expect(screen.getByRole('radio', { name: 'Light theme' })).toBeChecked()
  })

  // main.tsx calls this before the first render so a pinned theme is applied
  // without waiting for the toggle to mount.
  it('restoreTheme applies the stored choice with no component rendered', () => {
    window.localStorage.setItem('pm-theme', 'dark')

    restoreTheme()

    expect(document.documentElement.dataset.theme).toBe('dark')
  })

  it('ignores a stored value that is not a theme', () => {
    window.localStorage.setItem('pm-theme', 'sepia')

    render(<ThemeToggle />)

    expect(document.documentElement.dataset.theme).toBeUndefined()
    expect(
      screen.getByRole('radio', { name: 'Follow system theme' }),
    ).toBeChecked()
  })
})
