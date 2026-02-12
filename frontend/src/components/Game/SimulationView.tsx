import React, { useEffect, useRef, useState, useCallback } from 'react'
import {
  Ball,
  Pin,
  SimulationState,
  PHYSICS_CONSTANTS,
  createInitialBall,
  createInitialPins,
  calculateInitialVelocity,
  getInitialPinPositions,
} from '@/types/physics'
import { PhysicsEngine } from './BallPhysics'
import { renderLane } from './LaneRenderer'

interface SimulationViewProps {
  pinsStanding: number
  canRoll: boolean
  loading: boolean
  onRoll: (pins: number) => void
  className?: string
}

export function SimulationView({
  pinsStanding,
  canRoll,
  loading,
  onRoll,
  className = '',
}: SimulationViewProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null)
  const animationRef = useRef<number | null>(null)
  const startTimeRef = useRef<number>(0)
  const prevPinsStandingRef = useRef<number>(pinsStanding)

  // Physics state
  const [ball, setBall] = useState<Ball>(createInitialBall())
  const [pins, setPins] = useState<Pin[]>(createInitialPins())
  const [simulationState, setSimulationState] = useState<SimulationState>('AIMING')

  // Control state
  const [power, setPower] = useState<number>(PHYSICS_CONSTANTS.POWER_DEFAULT)
  const [angle, setAngle] = useState<number>(PHYSICS_CONSTANTS.ANGLE_DEFAULT)

  // Physics engine ref (to avoid recreating it)
  const physicsRef = useRef<PhysicsEngine | null>(null)

  // Result feedback state
  const [lastKnocked, setLastKnocked] = useState<number | null>(null)
  const [showResult, setShowResult] = useState(false)

  // Determine if last roll was strike or spare
  const isStrike = lastKnocked === 10 && pinsStanding === 10
  const isSpare = lastKnocked !== null && lastKnocked === pinsStanding && pinsStanding + lastKnocked === 10

  // Initialize or reset pins based on pinsStanding prop
  // This handles 10th frame correctly: pinsStanding=10 means reset all pins
  useEffect(() => {
    if (simulationState === 'AIMING' || simulationState === 'SETUP') {
      // Detect if pins were reset (e.g., strike/spare in 10th frame bonus roll)
      const pinsWereReset = pinsStanding > prevPinsStandingRef.current || pinsStanding === 10

      // Only update pins if they changed or were reset
      if (pinsWereReset || prevPinsStandingRef.current !== pinsStanding) {
        const newPins = createInitialPins()
        const pinsToKnock = 10 - pinsStanding

        // Knock down pins - use a pattern that simulates typical bowling
        // (outer pins tend to fall first when ball goes down middle)
        const knockPattern = [7, 10, 4, 6, 2, 3, 8, 9, 5, 1] // typical fall order

        for (let i = 0; i < pinsToKnock && i < knockPattern.length; i++) {
          const pinIndex = newPins.findIndex(p => p.id === knockPattern[i])
          if (pinIndex !== -1) {
            newPins[pinIndex].isKnocked = true
            // Move knocked pins off the lane
            newPins[pinIndex].x = -100
            newPins[pinIndex].y = -100
          }
        }

        setPins(newPins)
        setBall(createInitialBall())
      }

      prevPinsStandingRef.current = pinsStanding
    }
  }, [pinsStanding, simulationState])

  // Render function
  const render = useCallback(() => {
    const canvas = canvasRef.current
    if (!canvas) return

    const ctx = canvas.getContext('2d')
    if (!ctx) return

    const showAimingGuide = simulationState === 'AIMING' && canRoll && !loading

    renderLane(
      ctx,
      canvas.width,
      canvas.height,
      ball,
      pins,
      showAimingGuide,
      power,
      angle
    )
  }, [ball, pins, simulationState, canRoll, loading, power, angle])

  // Animation loop
  const animate = useCallback(
    (timestamp: number) => {
      if (simulationState !== 'ROLLING' && simulationState !== 'RESOLVING') {
        render()
        animationRef.current = requestAnimationFrame(animate)
        return
      }

      if (!physicsRef.current) {
        animationRef.current = requestAnimationFrame(animate)
        return
      }

      // Check timeout
      const elapsed = timestamp - startTimeRef.current
      if (elapsed > PHYSICS_CONSTANTS.MAX_SIMULATION_TIME) {
        // Timeout - count pins and complete
        const knocked = physicsRef.current.countKnockedPins()
        setLastKnocked(knocked)
        setShowResult(true)
        setSimulationState('COMPLETE')
        onRoll(knocked)
        return
      }

      // Update physics
      physicsRef.current.update()

      // Update state from physics
      setBall({ ...physicsRef.current.ball })
      setPins([...physicsRef.current.pins])

      // Check if ball has stopped or exited
      if (
        physicsRef.current.isBallStopped() ||
        physicsRef.current.isBallExited()
      ) {
        setSimulationState('RESOLVING')
      }

      // In resolving state, wait for pins to settle
      if (simulationState === 'RESOLVING') {
        if (physicsRef.current.havePinsSettled()) {
          const knocked = physicsRef.current.countKnockedPins()
          setLastKnocked(knocked)
          setShowResult(true)
          setSimulationState('COMPLETE')
          onRoll(knocked)
          return
        }
      }

      render()
      animationRef.current = requestAnimationFrame(animate)
    },
    [simulationState, onRoll, render]
  )

  // Start animation loop
  useEffect(() => {
    animationRef.current = requestAnimationFrame(animate)
    return () => {
      if (animationRef.current) {
        cancelAnimationFrame(animationRef.current)
      }
    }
  }, [animate])

  // Handle roll button click
  const handleRoll = () => {
    if (!canRoll || loading || simulationState !== 'AIMING') return

    // Calculate initial velocity
    const { vx, vy } = calculateInitialVelocity(power, angle)

    // Set ball velocity
    const newBall = { ...ball, vx, vy }
    setBall(newBall)

    // Create physics engine
    physicsRef.current = new PhysicsEngine(newBall, pins)

    // Start simulation
    startTimeRef.current = performance.now()
    setSimulationState('ROLLING')
  }

  // Reset to aiming state after roll completes
  useEffect(() => {
    if (simulationState === 'COMPLETE') {
      // Small delay before resetting to AIMING
      const timeout = setTimeout(() => {
        setSimulationState('AIMING')
        setBall(createInitialBall())
        physicsRef.current = null
        setShowResult(false)
      }, 1500) // Longer delay to show result
      return () => clearTimeout(timeout)
    }
  }, [simulationState])

  // Handle canvas resize
  useEffect(() => {
    const handleResize = () => {
      const canvas = canvasRef.current
      if (!canvas) return

      const container = canvas.parentElement
      if (!container) return

      // Set canvas size to match container
      const rect = container.getBoundingClientRect()
      canvas.width = rect.width
      canvas.height = rect.height

      render()
    }

    handleResize()
    window.addEventListener('resize', handleResize)
    return () => window.removeEventListener('resize', handleResize)
  }, [render])

  const isRolling = simulationState === 'ROLLING' || simulationState === 'RESOLVING'
  const controlsDisabled = !canRoll || loading || isRolling

  return (
    <div className={`flex flex-col items-center gap-4 ${className}`}>
      {/* Canvas Container - Responsive sizing */}
      <div className="w-full aspect-[2/3] bg-gray-900 rounded-lg overflow-hidden touch-none relative">
        <canvas
          ref={canvasRef}
          className="w-full h-full block"
          style={{ touchAction: 'none' }}
        />

        {/* Result Overlay */}
        {showResult && lastKnocked !== null && (
          <div className="absolute inset-0 flex items-center justify-center bg-black/50 animate-fade-in">
            <div className="text-center p-6 bg-white rounded-2xl shadow-2xl transform animate-bounce-in">
              {isStrike ? (
                <>
                  <div className="text-6xl mb-2">🎳</div>
                  <div className="text-4xl font-bold text-green-600">STRIKE!</div>
                  <div className="text-lg text-gray-600 mt-1">All 10 pins!</div>
                </>
              ) : isSpare ? (
                <>
                  <div className="text-6xl mb-2">🎯</div>
                  <div className="text-4xl font-bold text-blue-600">SPARE!</div>
                  <div className="text-lg text-gray-600 mt-1">{lastKnocked} pins!</div>
                </>
              ) : (
                <>
                  <div className="text-5xl mb-2">{lastKnocked === 0 ? '😅' : lastKnocked >= 7 ? '🔥' : '👍'}</div>
                  <div className="text-4xl font-bold text-gray-800">
                    {lastKnocked === 0 ? 'Gutter!' : `${lastKnocked} Pins!`}
                  </div>
                  <div className="text-lg text-gray-600 mt-1">
                    {lastKnocked === 0 ? 'Better luck next time!' : lastKnocked >= 7 ? 'Great roll!' : 'Good try!'}
                  </div>
                </>
              )}
            </div>
          </div>
        )}
      </div>

      {/* Controls - Touch-friendly with larger hit targets */}
      <div className="w-full space-y-4 px-2">
        {/* Power Control */}
        <div className="space-y-2">
          <div className="flex justify-between items-center">
            <label className="text-sm font-medium text-gray-700">Power</label>
            <span className="text-sm font-semibold text-gray-800">{power}%</span>
          </div>
          <input
            type="range"
            min={PHYSICS_CONSTANTS.POWER_MIN}
            max={PHYSICS_CONSTANTS.POWER_MAX}
            value={power}
            onChange={(e) => setPower(Number(e.target.value))}
            disabled={controlsDisabled}
            className="w-full h-3 bg-gray-200 rounded-lg appearance-none cursor-pointer disabled:opacity-50
                       [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-6 [&::-webkit-slider-thumb]:h-6
                       [&::-webkit-slider-thumb]:bg-blue-500 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:cursor-pointer
                       [&::-webkit-slider-thumb]:hover:bg-blue-600 [&::-webkit-slider-thumb]:active:bg-blue-700
                       [&::-moz-range-thumb]:w-6 [&::-moz-range-thumb]:h-6 [&::-moz-range-thumb]:bg-blue-500
                       [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-0 [&::-moz-range-thumb]:cursor-pointer"
          />
          <div className="flex justify-between text-xs text-gray-500">
            <span>Weak</span>
            <span>Strong</span>
          </div>
        </div>

        {/* Angle Control */}
        <div className="space-y-2">
          <div className="flex justify-between items-center">
            <label className="text-sm font-medium text-gray-700">Angle</label>
            <span className="text-sm font-semibold text-gray-800">{angle > 0 ? '+' : ''}{angle}°</span>
          </div>
          <input
            type="range"
            min={PHYSICS_CONSTANTS.ANGLE_MIN}
            max={PHYSICS_CONSTANTS.ANGLE_MAX}
            value={angle}
            onChange={(e) => setAngle(Number(e.target.value))}
            disabled={controlsDisabled}
            className="w-full h-3 bg-gray-200 rounded-lg appearance-none cursor-pointer disabled:opacity-50
                       [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:w-6 [&::-webkit-slider-thumb]:h-6
                       [&::-webkit-slider-thumb]:bg-green-500 [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:cursor-pointer
                       [&::-webkit-slider-thumb]:hover:bg-green-600 [&::-webkit-slider-thumb]:active:bg-green-700
                       [&::-moz-range-thumb]:w-6 [&::-moz-range-thumb]:h-6 [&::-moz-range-thumb]:bg-green-500
                       [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-0 [&::-moz-range-thumb]:cursor-pointer"
          />
          <div className="flex justify-between text-xs text-gray-500">
            <span>← Left</span>
            <span>Center</span>
            <span>Right →</span>
          </div>
        </div>

        {/* Roll Button - Large touch target */}
        <button
          onClick={handleRoll}
          disabled={controlsDisabled}
          className="w-full py-4 px-6 text-lg font-bold rounded-xl transition-colors
                     bg-blue-500 text-white
                     hover:bg-blue-600 active:bg-blue-700 active:scale-95
                     disabled:bg-gray-300 disabled:text-gray-500 disabled:cursor-not-allowed
                     shadow-lg hover:shadow-xl disabled:shadow-none"
        >
          {isRolling ? 'Rolling...' : loading ? 'Loading...' : '🎳 ROLL!'}
        </button>

        {/* Status */}
        {!canRoll && (
          <p className="text-center text-gray-600 text-sm py-2">
            Frame complete - waiting for next turn
          </p>
        )}
      </div>
    </div>
  )
}
