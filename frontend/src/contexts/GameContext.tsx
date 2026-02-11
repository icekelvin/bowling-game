import React, { createContext, useContext, useState, useCallback, ReactNode } from 'react'
import type { Game } from '@/types'
import * as api from '@/api/client'

interface GameContextType {
  game: Game | null
  loading: boolean
  error: string | null
  startNewGame: () => Promise<void>
  recordRoll: (pins: number) => Promise<void>
  refreshGame: () => Promise<void>
  clearError: () => void
}

const GameContext = createContext<GameContextType | undefined>(undefined)

export function GameProvider({ children }: { children: ReactNode }) {
  const [game, setGame] = useState<Game | null>(null)
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const clearError = useCallback(() => {
    setError(null)
  }, [])

  const startNewGame = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const newGame = await api.createGame()
      setGame(newGame)
    } catch (err) {
      setError(api.getApiError(err))
    } finally {
      setLoading(false)
    }
  }, [])

  const recordRoll = useCallback(
    async (pins: number) => {
      if (!game) return

      setLoading(true)
      setError(null)
      try {
        const updatedGame = await api.recordRoll(game.id, { pins })
        setGame(updatedGame)
      } catch (err) {
        setError(api.getApiError(err))
        throw err
      } finally {
        setLoading(false)
      }
    },
    [game]
  )

  const refreshGame = useCallback(async () => {
    if (!game) return

    setLoading(true)
    setError(null)
    try {
      const updatedGame = await api.getGame(game.id)
      setGame(updatedGame)
    } catch (err) {
      setError(api.getApiError(err))
    } finally {
      setLoading(false)
    }
  }, [game?.id])

  return (
    <GameContext.Provider
      value={{
        game,
        loading,
        error,
        startNewGame,
        recordRoll,
        refreshGame,
        clearError,
      }}
    >
      {children}
    </GameContext.Provider>
  )
}

export function useGame() {
  const context = useContext(GameContext)
  if (!context) {
    throw new Error('useGame must be used within GameProvider')
  }
  return context
}
