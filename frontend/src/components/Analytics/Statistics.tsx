import React from 'react'
import type { Analytics } from '@/types'

interface StatisticsProps {
  analytics: Analytics | null
  loading: boolean
}

export function Statistics({ analytics, loading }: StatisticsProps) {
  if (loading) {
    return (
      <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4">
        {[1, 2, 3, 4, 5, 6].map((i) => (
          <div key={i} className="bg-white rounded-lg shadow p-4 animate-pulse">
            <div className="h-4 bg-gray-200 rounded mb-2"></div>
            <div className="h-8 bg-gray-200 rounded"></div>
          </div>
        ))}
      </div>
    )
  }

  if (!analytics) {
    return (
      <div className="bg-white rounded-lg shadow p-6 text-center text-gray-600">
        No analytics data available
      </div>
    )
  }

  const stats = [
    { label: 'Total Games', value: analytics.total_games, color: 'bg-blue-500' },
    { label: 'Average Score', value: analytics.average_score.toFixed(1), color: 'bg-green-500' },
    { label: 'High Score', value: analytics.high_score, color: 'bg-yellow-500' },
    { label: 'Low Score', value: analytics.low_score, color: 'bg-red-500' },
    { label: 'Strike Rate', value: `${analytics.strike_rate.toFixed(1)}%`, color: 'bg-purple-500' },
    { label: 'Spare Rate', value: `${analytics.spare_rate.toFixed(1)}%`, color: 'bg-indigo-500' },
  ]

  return (
    <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-4">
      {stats.map((stat, idx) => (
        <div key={idx} className="bg-white rounded-lg shadow p-4">
          <div className={`text-sm font-medium text-gray-600 mb-1`}>{stat.label}</div>
          <div className={`text-2xl font-bold text-gray-800`}>{stat.value}</div>
          <div className={`h-1 ${stat.color} rounded mt-2`}></div>
        </div>
      ))}
    </div>
  )
}
