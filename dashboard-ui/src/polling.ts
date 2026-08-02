export function hasPollingBlockingFocus(): boolean {
  const activeElement = document.activeElement
  if (!(activeElement instanceof HTMLElement)) {
    return false
  }

  if (
    activeElement === document.body ||
    activeElement === document.documentElement ||
    activeElement.tabIndex < 0
  ) {
    return false
  }

  return activeElement.matches(
    'a[href], button, input:not([type="hidden"]), select, textarea, summary, [contenteditable="true"], [role="button"], [role="link"]',
  )
}
