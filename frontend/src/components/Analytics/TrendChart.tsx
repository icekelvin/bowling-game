import React from 'react'
import {
  LineChart,
  Line,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
} from 'recharts'
import type { Analytics } from '@/types'

interface TrendChartProps {
  analytics: Analytics | null
  loading: boolean
}

export function TrendChart({ analytics, loading }: TrendChartProps) {
  if (loading) {
    return (
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Score Trends</h2>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    )
  }

  if (!analytics || analytics.scores_over_time.length === 0) {
    return (
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Score Trends</h2>
        <p className="text-gray-600">No games played yet</p>
      </div>
    )
  }

  const chartData = analytics.scores_over_time.map((entry) => ({
    date: new Date(entry.date).toLocaleDateString(),
    score: entry.score,
    gameId: entry.game_id,
  }))

  return (
    <div className="bg-white rounded-lg shadow p-6">
      <h2 className="text-xl font-bold mb-4">Score Trends</h2>
      <ResponsiveContainer width="100%" height={300}>
        <LineChart data={chartData}>
          <CartesianGrid strokeDasharray="3 3" />
          <XAxis dataKey="date" />
          <YAxis domain={[0, 300]} />
          <Tooltip
            formatter={(value: number) => [`Score: ${value}`, '']}
            labelFormatter={(label) => `Date: ${label}`}
          />
          <Line type="monotone" dataKey="score" stroke="#3b82f6" strokeWidth={2} dot={{ r: 4 }} />
        </LineChart>
      </ResponsiveContainer>
    </div>
  )
}
