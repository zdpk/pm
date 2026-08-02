import MonitorIcon from 'lucide-react/dist/esm/icons/monitor'
import MoonIcon from 'lucide-react/dist/esm/icons/moon'
import SunIcon from 'lucide-react/dist/esm/icons/sun'
import { useCallback, useEffect, useState } from 'react'

import {
  applyChoice,
  readStoredChoice,
  storeChoice,
  type ThemeChoice,
} from '@/theme-store'

const OPTIONS = [
  { value: 'system', label: 'Follow system theme', Icon: MonitorIcon },
  { value: 'light', label: 'Light theme', Icon: SunIcon },
  { value: 'dark', label: 'Dark theme', Icon: MoonIcon },
] as const satisfies readonly { value: ThemeChoice; label: string; Icon: unknown }[]

export function ThemeToggle() {
  const [choice, setChoice] = useState<ThemeChoice>(readStoredChoice)

  useEffect(() => {
    applyChoice(choice)
  }, [choice])

  const select = useCallback((next: ThemeChoice) => {
    setChoice(next)
    storeChoice(next)
  }, [])

  return (
    <div className="as-segmented" role="radiogroup" aria-label="Theme">
      {OPTIONS.map(({ value, label, Icon }) => (
        <button
          key={value}
          type="button"
          role="radio"
          aria-checked={choice === value}
          aria-label={label}
          onClick={() => select(value)}
        >
          <Icon aria-hidden="true" />
        </button>
      ))}
    </div>
  )
}
