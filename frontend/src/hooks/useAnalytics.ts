import { useState, useEffect, useCallback } from 'react'
import type { Analytics, FrameStats } from '@/types'
import * as api from '@/api/client'

export function useAnalytics() {
  const [analytics, setAnalytics] = useState<Analytics | null>(null)
  const [frameStats, setFrameStats] = useState<FrameStats[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const fetchAnalytics = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const [analyticsData, frameStatsData] = await Promise.all([
        api.getAnalytics(),
        api.getFrameStats(),
      ])
      setAnalytics(analyticsData)
      setFrameStats(frameStatsData)
    } catch (err) {
      setError(api.getApiError(err))
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    fetchAnalytics()
  }, [fetchAnalytics])

  return { analytics, frameStats, loading, error, refresh: fetchAnalytics }
}
