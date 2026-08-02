import { cleanup, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, it, vi } from 'vitest'

import { Select, type SelectOption } from '@/select'

const OPTIONS: SelectOption[] = [
  { value: 'all', label: 'All workspaces', count: 7 },
  { value: 'personal', label: 'personal', count: 4 },
  { value: 'prod', label: 'prod', count: 2 },
  { value: 'shared', label: 'shared', count: 1 },
]

function renderSelect(value = 'all') {
  const onChange = vi.fn()
  render(
    <Select
      label="Workspace"
      value={value}
      options={OPTIONS}
      onChange={onChange}
    />,
  )
  return { onChange, trigger: screen.getByRole('combobox', { name: 'Workspace' }) }
}

describe('Select', () => {
  afterEach(cleanup)

  it('shows the label and the selected value in one trigger', () => {
    const { trigger } = renderSelect('personal')

    expect(within(trigger).getByText('Workspace')).toBeVisible()
    expect(within(trigger).getByText('personal')).toBeVisible()
    expect(trigger).toHaveAttribute('aria-expanded', 'false')
  })

  // The whole reason a native <select> was replaced: it cannot report a facet
  // count, and the count is what tells you whether a filter is worth applying.
  it('lists options with their facet counts once opened', async () => {
    const user = userEvent.setup()
    const { trigger } = renderSelect()

    await user.click(trigger)

    const listbox = screen.getByRole('listbox', { name: 'Workspace' })
    expect(trigger).toHaveAttribute('aria-expanded', 'true')
    expect(within(listbox).getByRole('option', { name: /personal/ })).toHaveTextContent('4')
    expect(
      within(listbox).getByRole('option', { name: /All workspaces/ }),
    ).toHaveAttribute('aria-selected', 'true')
  })

  it('inverts to ink only while a constraint is applied', () => {
    const { trigger } = renderSelect('personal')
    expect(trigger.className).toContain('is-active')

    cleanup()

    const neutral = renderSelect('all')
    expect(neutral.trigger.className).not.toContain('is-active')
  })

  it('commits a choice on click', async () => {
    const user = userEvent.setup()
    const { onChange, trigger } = renderSelect()

    await user.click(trigger)
    await user.click(screen.getByRole('option', { name: /prod/ }))

    expect(onChange).toHaveBeenCalledWith('prod')
    expect(screen.queryByRole('listbox')).not.toBeInTheDocument()
  })

  it('opens, moves and commits from the keyboard alone', async () => {
    const user = userEvent.setup()
    const { onChange, trigger } = renderSelect()

    trigger.focus()
    await user.keyboard('{ArrowDown}')
    expect(screen.getByRole('listbox')).toBeVisible()

    await user.keyboard('{ArrowDown}{ArrowDown}{Enter}')

    expect(onChange).toHaveBeenCalledWith('prod')
  })

  it('closes on Escape and returns focus to the trigger', async () => {
    const user = userEvent.setup()
    const { onChange, trigger } = renderSelect()

    await user.click(trigger)
    await user.keyboard('{Escape}')

    expect(screen.queryByRole('listbox')).not.toBeInTheDocument()
    expect(trigger).toHaveFocus()
    expect(onChange).not.toHaveBeenCalled()
  })

  it('closes when a pointer lands outside without choosing anything', async () => {
    const user = userEvent.setup()
    const { onChange, trigger } = renderSelect()

    await user.click(trigger)
    await user.click(document.body)

    expect(screen.queryByRole('listbox')).not.toBeInTheDocument()
    expect(onChange).not.toHaveBeenCalled()
  })
})
