import React from 'react'
import type { FrameStats as FrameStatsType } from '@/types'

interface FrameStatisticsProps {
  frameStats: FrameStatsType[]
  loading: boolean
}

export function FrameStatistics({ frameStats, loading }: FrameStatisticsProps) {
  if (loading) {
    return (
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Frame-by-Frame Statistics</h2>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    )
  }

  if (frameStats.length === 0) {
    return (
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Frame-by-Frame Statistics</h2>
        <p className="text-gray-600">No frame data available</p>
      </div>
    )
  }

  const maxStrikes = Math.max(...frameStats.map((f) => f.strikes), 1)
  const maxSpares = Math.max(...frameStats.map((f) => f.spares), 1)

  return (
    <div className="bg-white rounded-lg shadow p-6">
      <h2 className="text-xl font-bold mb-4">Frame-by-Frame Statistics</h2>
      <div className="overflow-x-auto">
        <table className="min-w-full">
          <thead>
            <tr className="border-b">
              <th className="px-4 py-2 text-left">Frame</th>
              <th className="px-4 py-2 text-left">Avg Score</th>
              <th className="px-4 py-2 text-left">Strikes</th>
              <th className="px-4 py-2 text-left">Spares</th>
              <th className="px-4 py-2 text-left">Total</th>
            </tr>
          </thead>
          <tbody>
            {frameStats.map((frame) => (
              <tr key={frame.frame_number} className="border-b">
                <td className="px-4 py-3 font-bold">{frame.frame_number}</td>
                <td className="px-4 py-3">{frame.average_score.toFixed(1)}</td>
                <td className="px-4 py-3">
                  <div className="flex items-center gap-2">
                    <span>{frame.strikes}</span>
                    <div className="w-24 h-2 bg-gray-200 rounded-full overflow-hidden">
                      <div
                        className="h-full bg-purple-500"
                        style={{ width: `${(frame.strikes / maxStrikes) * 100}%` }}
                      ></div>
                    </div>
                  </div>
                </td>
                <td className="px-4 py-3">
                  <div className="flex items-center gap-2">
                    <span>{frame.spares}</span>
                    <div className="w-24 h-2 bg-gray-200 rounded-full overflow-hidden">
                      <div
                        className="h-full bg-indigo-500"
                        style={{ width: `${(frame.spares / maxSpares) * 100}%` }}
                      ></div>
                    </div>
                  </div>
                </td>
                <td className="px-4 py-3">{frame.total_frames}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}
