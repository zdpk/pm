import { useCallback, useEffect, useRef, useState } from 'react'

import {
  parseProjectPortfolioSnapshot,
  type ProjectPortfolioSnapshot,
} from '@/dashboard-projects'
import { hasPollingBlockingFocus } from '@/polling'

export const PROJECTS_POLL_INTERVAL_MS = 30_000

interface ProjectsState {
  data: ProjectPortfolioSnapshot | null
  error: string | null
  isLoading: boolean
  isRefreshing: boolean
}

interface RefreshOptions {
  revalidate?: boolean
}

const INITIAL_STATE: ProjectsState = {
  data: null,
  error: null,
  isLoading: true,
  isRefreshing: false,
}

export function useProjects() {
  const [state, setState] = useState<ProjectsState>(INITIAL_STATE)
  const [isPaused, setIsPaused] = useState(false)
  const requestRef = useRef<{
    controller: AbortController
    promise: Promise<void>
  } | null>(null)

  const refresh = useCallback((options: RefreshOptions = {}) => {
    if (requestRef.current) {
      return requestRef.current.promise
    }

    const controller = new AbortController()
    setState((current) => ({
      ...current,
      error: null,
      isRefreshing: current.data !== null,
    }))

    const promise = (async () => {
      try {
        const response = await fetch('/api/projects', {
          headers: {
            accept: 'application/json',
            ...(options.revalidate ? { 'cache-control': 'no-cache' } : {}),
          },
          signal: controller.signal,
        })
        if (!response.ok) {
          throw new Error(`Projects request failed (${response.status}).`)
        }

        const data = parseProjectPortfolioSnapshot(await response.json())
        if (controller.signal.aborted) {
          return
        }
        setState({
          data,
          error: null,
          isLoading: false,
          isRefreshing: false,
        })
      } catch (error) {
        if (controller.signal.aborted) {
          return
        }
        setState((current) => ({
          ...current,
          error:
            error instanceof Error
              ? error.message
              : 'The project portfolio could not be loaded.',
          isLoading: false,
          isRefreshing: false,
        }))
      } finally {
        if (requestRef.current?.controller === controller) {
          requestRef.current = null
        }
      }
    })()

    requestRef.current = { controller, promise }
    return promise
  }, [])

  useEffect(() => {
    void refresh()
    return () => {
      requestRef.current?.controller.abort()
      requestRef.current = null
    }
  }, [refresh])

  useEffect(() => {
    let timer: number | undefined
    let cancelled = false

    const schedule = () => {
      window.clearTimeout(timer)
      timer = undefined

      if (
        cancelled ||
        isPaused ||
        document.visibilityState !== 'visible'
      ) {
        return
      }

      timer = window.setTimeout(() => {
        if (hasPollingBlockingFocus()) {
          schedule()
          return
        }
        void refresh().finally(schedule)
      }, PROJECTS_POLL_INTERVAL_MS)
    }

    document.addEventListener('visibilitychange', schedule)
    document.addEventListener('focusin', schedule)
    document.addEventListener('focusout', schedule)
    window.addEventListener('focus', schedule)
    window.addEventListener('blur', schedule)
    schedule()

    return () => {
      cancelled = true
      window.clearTimeout(timer)
      document.removeEventListener('visibilitychange', schedule)
      document.removeEventListener('focusin', schedule)
      document.removeEventListener('focusout', schedule)
      window.removeEventListener('focus', schedule)
      window.removeEventListener('blur', schedule)
    }
  }, [isPaused, refresh])

  const togglePaused = useCallback(() => {
    setIsPaused((current) => !current)
  }, [])

  return {
    ...state,
    isPaused,
    refresh,
    togglePaused,
  }
}
