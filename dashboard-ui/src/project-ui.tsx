import type { ProjectDiagnostic } from '@/dashboard-projects'
import { formatTimestamp, humanizeState } from '@/project-display'

/**
 * The dashboard sorts every derived state into four buckets, and aster ships
 * exactly four badge treatments. They line up one to one, which is why this
 * screen needs no colour token of its own.
 *
 * The fourth bucket is the one that changed. It used to be a *filled* amber
 * chip, which made an unrecognised state the loudest thing in the row and gave
 * it the same shape as a real warning. `as-badge--tentative` keeps the warn
 * hue but drops the fill and dashes the border, so what separates "not
 * established" from "warning" is the border style rather than the tone.
 */
const POSITIVE_STATES = new Set([
  'active',
  'available',
  'configured',
  'present',
  'ready',
  'tasks_complete',
  'valid',
])
const NEGATIVE_STATES = new Set([
  'error',
  'invalid',
  'invalid_link',
  'invalid_path',
  'not_file',
  'too_large',
  'unreadable',
  'unsupported_version',
])
const NEUTRAL_STATES = new Set([
  'archived',
  'manifest_cache',
  'no_active_changes',
  'no_tasks',
  'not_configured',
  'skipped',
  'unavailable',
])

export function StateBadge({
  state,
  label,
}: {
  state: string
  label?: string
}) {
  const text = label ?? humanizeState(state)

  if (NEUTRAL_STATES.has(state)) {
    return <span className="as-badge">{text}</span>
  }

  const variant = POSITIVE_STATES.has(state)
    ? 'ok'
    : NEGATIVE_STATES.has(state)
      ? 'danger'
      : 'tentative'

  return (
    <span className={`as-badge as-badge--${variant}`}>
      <span className="as-badge__dot" />
      {text}
    </span>
  )
}

export function Freshness({
  value,
  prefix,
}: {
  value?: string
  prefix?: string
}) {
  if (!value) {
    return <span className="as-quiet">Not available</span>
  }

  return (
    <time dateTime={value} title={value}>
      {prefix}
      {formatTimestamp(value)}
    </time>
  )
}

/**
 * A diagnostic is an alert that happens to arrive in a list, so this reuses
 * `.as-alert` rather than inventing a panel. Severity picks the aster modifier,
 * and that is the last place on the screen where hue is allowed.
 *
 * The code is shown raw and monospaced instead of run through humanizeState().
 * `change.spec.unreadable` is a searchable string and a left-aligned mono column
 * groups repeats of it across projects; "Change spec unreadable" does neither.
 */
export function Diagnostics({
  diagnostics,
  title = 'Diagnostics',
  compact = false,
}: {
  diagnostics: ProjectDiagnostic[]
  title?: string
  compact?: boolean
}) {
  if (diagnostics.length === 0) {
    return null
  }

  const hasError = diagnostics.some(
    (diagnostic) => diagnostic.severity === 'error',
  )

  return (
    <section
      className={`as-alert as-alert--${hasError ? 'danger' : 'warn'}`}
      aria-label={title}
    >
      <div className="pm-diagnostics">
        {compact ? null : <span className="as-alert__title">{title}</span>}
        <ul className="pm-diagnostics__list">
          {diagnostics.map((diagnostic, index) => (
            <li
              className="pm-diagnostic"
              key={`${diagnostic.code}-${index}`}
            >
              <span className="pm-diagnostic__code">{diagnostic.code}</span>
              <span>{diagnostic.message}</span>
            </li>
          ))}
        </ul>
      </div>
    </section>
  )
}
