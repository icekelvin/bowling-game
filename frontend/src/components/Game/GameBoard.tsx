import React, { useEffect } from 'react'
import { useGame } from '@/contexts/GameContext'
import { useGameState } from '@/hooks/useGameState'
import { PinDisplay } from './PinDisplay'
import { ScoreSheet } from './ScoreSheet'
import { SimulationView } from './SimulationView'

export function GameBoard() {
  const { game, loading, error, startNewGame, recordRoll, clearError } = useGame()
  const { currentFrameNumber, pinsStanding, canRoll, maxPins, isGameComplete } = useGameState(game)

  useEffect(() => {
    // Auto-start a new game on mount if none exists
    if (!game && !loading) {
      startNewGame()
    }
  }, [game, loading, startNewGame])

  const handleRoll = async (pins: number) => {
    clearError()
    try {
      await recordRoll(pins)
    } catch (err) {
      // Error is set in context
    }
  }

  const handleNewGame = () => {
    if (confirm('Start a new game? Current game will be abandoned.')) {
      startNewGame()
    }
  }

  if (loading && !game) {
    return (
      <div className="flex items-center justify-center h-64">
        <div className="text-xl">Loading game...</div>
      </div>
    )
  }

  return (
    <div className="max-w-4xl mx-auto p-6">
      <div className="bg-white rounded-lg shadow-lg p-6">
        <div className="flex justify-between items-center mb-6">
          <h1 className="text-3xl font-bold text-gray-800">Bowling Game</h1>
          <button
            onClick={handleNewGame}
            className="px-4 py-2 bg-green-500 text-white rounded-lg hover:bg-green-600"
          >
            New Game
          </button>
        </div>

        {error && (
          <div className="mb-4 p-4 bg-red-100 border border-red-400 text-red-700 rounded">
            {error}
            <button onClick={clearError} className="ml-4 font-bold">
              ×
            </button>
          </div>
        )}

        {game && (
          <>
            <div className="mb-6">
              <ScoreSheet frames={game.frames} currentFrame={game.current_frame} />
            </div>

            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              <div>
                <h2 className="text-xl font-semibold mb-4 text-center">
                  Frame {currentFrameNumber}
                </h2>
                <PinDisplay pinsStanding={pinsStanding} />
              </div>

              <div>
                <h2 className="text-xl font-semibold mb-4 text-center">Roll Controls</h2>
                <SimulationView
                  pinsStanding={pinsStanding}
                  canRoll={canRoll}
                  loading={loading}
                  onRoll={handleRoll}
                />
              </div>
            </div>

            {isGameComplete && (
              <div className="mt-6 p-4 bg-green-100 border border-green-400 text-green-700 rounded-lg text-center">
                <p className="text-2xl font-bold">Game Complete!</p>
                <p className="text-xl">Final Score: {game.final_score}</p>
              </div>
            )}
          </>
        )}
      </div>
    </div>
  )
}
