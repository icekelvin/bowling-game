// Physics types for bowling simulation

// Simulation state machine states
export type SimulationState = 'SETUP' | 'AIMING' | 'ROLLING' | 'RESOLVING' | 'COMPLETE'

// Ball state
export interface Ball {
  x: number
  y: number
  vx: number // velocity x
  vy: number // velocity y
  radius: number
}

// Pin state
export interface Pin {
  id: number // 1-10
  x: number
  y: number
  vx: number // velocity x (when knocked)
  vy: number // velocity y (when knocked)
  radius: number
  isKnocked: boolean
  rotation: number // rotation angle when knocked
}

// Physics configuration constants
export const PHYSICS_CONSTANTS = {
  // Lane dimensions (virtual units)
  LANE_WIDTH: 200,
  LANE_LENGTH: 600,
  PIN_DECK_START: 500,

  // Ball properties
  BALL_RADIUS: 10,
  BALL_MAX_VELOCITY: 15, // px/frame at 100% power

  // Pin properties
  PIN_RADIUS: 8,

  // Physics parameters
  FRICTION: 0.98, // velocity multiplier per frame
  STOP_THRESHOLD: 0.1, // velocity below which ball stops
  PIN_FRICTION: 0.95, // pin velocity decay
  COLLISION_DAMPING: 0.8, // energy retained in collisions

  // Simulation limits
  MAX_SIMULATION_TIME: 3000, // 3 seconds in ms
  TARGET_FPS: 60,

  // Control ranges
  POWER_MIN: 0,
  POWER_MAX: 100,
  POWER_DEFAULT: 50,
  ANGLE_MIN: -15, // degrees
  ANGLE_MAX: 15,
  ANGLE_DEFAULT: 0,
} as const

// Pin starting positions (standard 10-pin triangle formation)
// Arranged from back (pin 10,7,8,9) to front (pin 1)
export function getInitialPinPositions(): Omit<Pin, 'vx' | 'vy' | 'isKnocked' | 'rotation'>[] {
  const centerX = PHYSICS_CONSTANTS.LANE_WIDTH / 2
  const pinDeckY = PHYSICS_CONSTANTS.PIN_DECK_START
  const pinSpacingX = 20 // horizontal spacing between pins
  const pinSpacingY = 18 // vertical spacing between rows

  return [
    // Row 1 (front) - Pin 1
    { id: 1, x: centerX, y: pinDeckY + pinSpacingY * 3, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    // Row 2 - Pins 2, 3
    { id: 2, x: centerX - pinSpacingX / 2, y: pinDeckY + pinSpacingY * 2, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    { id: 3, x: centerX + pinSpacingX / 2, y: pinDeckY + pinSpacingY * 2, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    // Row 3 - Pins 4, 5, 6
    { id: 4, x: centerX - pinSpacingX, y: pinDeckY + pinSpacingY, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    { id: 5, x: centerX, y: pinDeckY + pinSpacingY, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    { id: 6, x: centerX + pinSpacingX, y: pinDeckY + pinSpacingY, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    // Row 4 (back) - Pins 7, 8, 9, 10
    { id: 7, x: centerX - pinSpacingX * 1.5, y: pinDeckY, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    { id: 8, x: centerX - pinSpacingX / 2, y: pinDeckY, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    { id: 9, x: centerX + pinSpacingX / 2, y: pinDeckY, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
    { id: 10, x: centerX + pinSpacingX * 1.5, y: pinDeckY, radius: PHYSICS_CONSTANTS.PIN_RADIUS },
  ]
}

// Create initial ball state
export function createInitialBall(): Ball {
  return {
    x: PHYSICS_CONSTANTS.LANE_WIDTH / 2,
    y: 50, // Start near the top (foul line)
    vx: 0,
    vy: 0,
    radius: PHYSICS_CONSTANTS.BALL_RADIUS,
  }
}

// Create initial pins state
export function createInitialPins(): Pin[] {
  return getInitialPinPositions().map((pin) => ({
    ...pin,
    vx: 0,
    vy: 0,
    isKnocked: false,
    rotation: 0,
  }))
}

// Calculate initial ball velocity from power and angle
export function calculateInitialVelocity(power: number, angleDegrees: number): { vx: number; vy: number } {
  const powerRatio = power / 100
  const angleRadians = (angleDegrees * Math.PI) / 180

  const speed = powerRatio * PHYSICS_CONSTANTS.BALL_MAX_VELOCITY
  const vx = speed * Math.sin(angleRadians)
  const vy = speed * Math.cos(angleRadians)

  return { vx, vy }
}
