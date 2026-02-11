import { useMemo } from 'react'
import type { Game } from '@/types'

export function useGameState(game: Game | null) {
  const currentFrame = useMemo(() => {
    if (!game) return null
    return game.frames[game.current_frame] || null
  }, [game])

  const currentFrameNumber = useMemo(() => {
    if (!game) return 0
    return game.current_frame + 1
  }, [game])

  const pinsStanding = useMemo(() => {
    if (!currentFrame) return 10
    const pinsKnocked = currentFrame.rolls.reduce((sum, roll) => sum + roll, 0)
    return 10 - pinsKnocked
  }, [currentFrame])

  const isGameComplete = game?.is_complete ?? false

  const canRoll = useMemo(() => {
    if (!game || isGameComplete) return false

    const frame = game.frames[game.current_frame]
    const frameNumber = game.current_frame + 1

    // 10th frame special handling
    if (frameNumber === 10) {
      // Can have up to 3 rolls if strike or spare
      if (frame.rolls.length === 0) return true
      if (frame.rolls.length === 1) return true
      if (frame.rolls.length === 2) {
        const firstTwo = frame.rolls[0] + frame.rolls[1]
        return firstTwo >= 10 // Strike or spare gets bonus roll
      }
      return false
    }

    // Frames 1-9: can roll if frame not complete
    return !frame.is_strike && frame.rolls.length < 2
  }, [game, isGameComplete])

  const maxPins = useMemo(() => {
    if (!currentFrame) return 10

    const pinsKnocked = currentFrame.rolls.reduce((sum, roll) => sum + roll, 0)

    // First roll of frame
    if (currentFrame.rolls.length === 0) return 10

    // Second roll (or later)
    return 10 - pinsKnocked
  }, [currentFrame])

  return {
    currentFrame,
    currentFrameNumber,
    pinsStanding,
    isGameComplete,
    canRoll,
    maxPins,
  }
}
