import { useCallback, useEffect, useId, useRef, useState } from 'react'

/**
 * aster's select — the one control the system replaces outright.
 *
 * A native `<select>` cannot be themed, cannot show a facet count, and cannot
 * put a label and a value inside one trigger. On the projects filter bar that
 * matters: five controls sit in a row, and an OS-drawn widget would be the only
 * square-cornered, chromatic thing on a page that has no other colour.
 *
 * The popup is a plain absolutely-positioned child rather than a portal. That
 * is safe here and only here: the filter bar has no `overflow: auto` ancestor,
 * so nothing clips it. Reusing this inside a scroll container needs a portal.
 */
export interface SelectOption {
  value: string
  label: string
  /** Facet count, when the caller knows one. Native <select> cannot show this. */
  count?: number
}

interface SelectProps {
  label: string
  value: string
  options: SelectOption[]
  /** The value that means "no constraint"; anything else inverts to ink. */
  neutralValue?: string
  onChange: (value: string) => void
}

export function Select({
  label,
  value,
  options,
  neutralValue = 'all',
  onChange,
}: SelectProps) {
  const [open, setOpen] = useState(false)
  const [cursor, setCursor] = useState(0)
  const rootRef = useRef<HTMLDivElement>(null)
  const triggerRef = useRef<HTMLButtonElement>(null)
  const listboxId = useId()

  const selectedIndex = Math.max(
    0,
    options.findIndex((option) => option.value === value),
  )
  const selected = options[selectedIndex]
  const constrained = value !== neutralValue

  const close = useCallback((focusTrigger: boolean) => {
    setOpen(false)
    // Returning focus is what makes Escape and click-away survivable for
    // keyboard users; skipped when the click landed somewhere else on purpose.
    if (focusTrigger) triggerRef.current?.focus()
  }, [])

  useEffect(() => {
    if (!open) return

    const onPointerDown = (event: PointerEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) setOpen(false)
    }
    // Capture phase: a click that both closes this popup and opens another
    // select should do the second thing, and bubbling would fight over it.
    document.addEventListener('pointerdown', onPointerDown, true)
    return () =>
      document.removeEventListener('pointerdown', onPointerDown, true)
  }, [open])

  const commit = (index: number) => {
    const option = options[index]
    if (option) onChange(option.value)
    close(true)
  }

  const onKeyDown = (event: React.KeyboardEvent) => {
    if (!open) {
      if (
        event.key === 'ArrowDown' ||
        event.key === 'ArrowUp' ||
        event.key === 'Enter' ||
        event.key === ' '
      ) {
        event.preventDefault()
        setCursor(selectedIndex)
        setOpen(true)
      }
      return
    }

    if (event.key === 'Escape') {
      event.preventDefault()
      close(true)
      return
    }
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      setCursor((current) => Math.min(current + 1, options.length - 1))
      return
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault()
      setCursor((current) => Math.max(current - 1, 0))
      return
    }
    if (event.key === 'Home') {
      event.preventDefault()
      setCursor(0)
      return
    }
    if (event.key === 'End') {
      event.preventDefault()
      setCursor(options.length - 1)
      return
    }
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault()
      commit(cursor)
    }
  }

  return (
    <div className="pm-select" ref={rootRef}>
      <button
        type="button"
        ref={triggerRef}
        className={`as-select${constrained ? ' is-active' : ''}`}
        role="combobox"
        aria-expanded={open}
        aria-controls={open ? listboxId : undefined}
        aria-haspopup="listbox"
        aria-label={label}
        onClick={() => {
          setCursor(selectedIndex)
          setOpen((current) => !current)
        }}
        onKeyDown={onKeyDown}
      >
        <span className="as-select__label">{label}</span>
        <span className="as-select__value">{selected?.label ?? '—'}</span>
        <span className="as-select__caret" aria-hidden="true">
          ▾
        </span>
      </button>

      {open ? (
        <ul
          className="as-listbox pm-select__popup"
          id={listboxId}
          role="listbox"
          aria-label={label}
        >
          {options.map((option, index) => (
            <li
              key={option.value}
              className={`as-option${index === cursor ? ' is-cursor' : ''}`}
              role="option"
              aria-selected={option.value === value}
              onClick={() => commit(index)}
              onPointerEnter={() => setCursor(index)}
            >
              <span className="as-option__tick" aria-hidden="true">
                {option.value === value ? '✓' : ''}
              </span>
              {option.label}
              {option.count === undefined ? null : (
                <span className="as-option__count">{option.count}</span>
              )}
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  )
}
