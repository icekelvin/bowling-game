import React from 'react'
import { useNavigate } from 'react-router-dom'
import type { GameSummary } from '@/types'
import * as api from '@/api/client'

interface GameHistoryProps {
  games: GameSummary[]
  loading: boolean
}

export function GameHistory({ games, loading }: GameHistoryProps) {
  const navigate = useNavigate()

  if (loading) {
    return (
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Game History</h2>
        <div className="space-y-2">
          {[1, 2, 3, 4, 5].map((i) => (
            <div key={i} className="h-16 bg-gray-100 rounded animate-pulse"></div>
          ))}
        </div>
      </div>
    )
  }

  if (games.length === 0) {
    return (
      <div className="bg-white rounded-lg shadow p-6">
        <h2 className="text-xl font-bold mb-4">Game History</h2>
        <p className="text-gray-600">No games played yet</p>
      </div>
    )
  }

  return (
    <div className="bg-white rounded-lg shadow p-6">
      <h2 className="text-xl font-bold mb-4">Game History</h2>
      <div className="overflow-x-auto">
        <table className="min-w-full">
          <thead>
            <tr className="border-b">
              <th className="px-4 py-2 text-left">Date</th>
              <th className="px-4 py-2 text-left">Score</th>
              <th className="px-4 py-2 text-left">Status</th>
              <th className="px-4 py-2 text-left">Action</th>
            </tr>
          </thead>
          <tbody>
            {games.map((game) => (
              <tr key={game.id} className="border-b hover:bg-gray-50">
                <td className="px-4 py-3">
                  {new Date(game.completed_at || game.started_at).toLocaleDateString()}
                </td>
                <td className="px-4 py-3 font-bold">
                  {game.final_score ?? 'In Progress'}
                </td>
                <td className="px-4 py-3">
                  {game.is_complete ? (
                    <span className="px-2 py-1 bg-green-100 text-green-800 rounded text-sm">
                      Complete
                    </span>
                  ) : (
                    <span className="px-2 py-1 bg-yellow-100 text-yellow-800 rounded text-sm">
                      In Progress
                    </span>
                  )}
                </td>
                <td className="px-4 py-3">
                  <button
                    onClick={() => navigate(`/game/${game.id}`)}
                    className="text-blue-500 hover:text-blue-700 font-medium"
                  >
                    View
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}

export async function getRecentGames(limit = 10): Promise<GameSummary[]> {
  return await api.listGames(true)
}
