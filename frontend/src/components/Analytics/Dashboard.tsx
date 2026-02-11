import React from 'react'
import { useAnalytics } from '@/hooks/useAnalytics'
import { Statistics } from './Statistics'
import { TrendChart } from './TrendChart'
import { GameHistory } from './GameHistory'
import { FrameStatistics } from './FrameStatistics'

export function Dashboard() {
  const { analytics, frameStats, loading, error, refresh } = useAnalytics()

  const [recentGames, setRecentGames] = React.useState<ReturnType<typeof GameHistory>['props']['games']>([])

  React.useEffect(() => {
    // Load recent games
    if (analytics) {
      import('./GameHistory').then((mod) => {
        mod.getRecentGames(10).then(setRecentGames).catch(console.error)
      })
    }
  }, [analytics])

  if (error) {
    return (
      <div className="max-w-6xl mx-auto p-6">
        <div className="bg-red-100 border border-red-400 text-red-700 rounded-lg p-4">
          <p>{error}</p>
          <button
            onClick={refresh}
            className="mt-2 px-4 py-2 bg-red-500 text-white rounded hover:bg-red-600"
          >
            Retry
          </button>
        </div>
      </div>
    )
  }

  return (
    <div className="max-w-6xl mx-auto p-6">
      <div className="mb-6">
        <h1 className="text-3xl font-bold text-gray-800">Analytics Dashboard</h1>
        <button
          onClick={refresh}
          className="mt-2 px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600"
        >
          Refresh
        </button>
      </div>

      <div className="space-y-6">
        <Statistics analytics={analytics} loading={loading} />

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
          <TrendChart analytics={analytics} loading={loading} />
          <FrameStatistics frameStats={frameStats} loading={loading} />
        </div>

        <GameHistory games={recentGames} loading={loading} />
      </div>
    </div>
  )
}
