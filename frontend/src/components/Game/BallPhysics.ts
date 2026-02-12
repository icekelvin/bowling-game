import { Ball, Pin, PHYSICS_CONSTANTS } from '@/types/physics'

// Collision result between two circles
interface CollisionResult {
  collided: boolean
  normalX: number
  normalY: number
  overlap: number
}

// Check collision between two circles
function checkCircleCollision(
  x1: number,
  y1: number,
  r1: number,
  x2: number,
  y2: number,
  r2: number
): CollisionResult {
  const dx = x2 - x1
  const dy = y2 - y1
  const distance = Math.sqrt(dx * dx + dy * dy)
  const minDistance = r1 + r2

  if (distance >= minDistance) {
    return { collided: false, normalX: 0, normalY: 0, overlap: 0 }
  }

  // Normal vector (direction from circle 1 to circle 2)
  const normalX = distance > 0 ? dx / distance : 1
  const normalY = distance > 0 ? dy / distance : 0
  const overlap = minDistance - distance

  return { collided: true, normalX, normalY, overlap }
}

// Resolve collision between ball and pin
function resolveBallPinCollision(ball: Ball, pin: Pin): void {
  const collision = checkCircleCollision(
    ball.x,
    ball.y,
    ball.radius,
    pin.x,
    pin.y,
    pin.radius
  )

  if (!collision.collided) return

  // Mark pin as knocked
  pin.isKnocked = true

  // Transfer momentum from ball to pin
  // Pin gets pushed in direction of collision normal
  const transferSpeed =
    Math.sqrt(ball.vx * ball.vx + ball.vy * ball.vy) *
    PHYSICS_CONSTANTS.COLLISION_DAMPING

  pin.vx = collision.normalX * transferSpeed
  pin.vy = collision.normalY * transferSpeed

  // Deflect ball slightly
  ball.vx -= collision.normalX * transferSpeed * 0.3
  ball.vy -= collision.normalY * transferSpeed * 0.3

  // Separate overlapping objects
  const separationX = collision.normalX * collision.overlap * 0.5
  const separationY = collision.normalY * collision.overlap * 0.5

  ball.x -= separationX
  ball.y -= separationY
  pin.x += separationX
  pin.y += separationY
}

// Resolve collision between two pins
function resolvePinPinCollision(pin1: Pin, pin2: Pin): void {
  // Only process if at least one pin is moving (knocked)
  if (!pin1.isKnocked && !pin2.isKnocked) return

  const collision = checkCircleCollision(
    pin1.x,
    pin1.y,
    pin1.radius,
    pin2.x,
    pin2.y,
    pin2.radius
  )

  if (!collision.collided) return

  // If pin2 was standing and pin1 is knocked, knock pin2
  if (pin1.isKnocked && !pin2.isKnocked) {
    pin2.isKnocked = true
    const transferSpeed =
      Math.sqrt(pin1.vx * pin1.vx + pin1.vy * pin1.vy) *
      PHYSICS_CONSTANTS.COLLISION_DAMPING
    pin2.vx = collision.normalX * transferSpeed
    pin2.vy = collision.normalY * transferSpeed
  }
  // If pin1 was standing and pin2 is knocked, knock pin1
  else if (pin2.isKnocked && !pin1.isKnocked) {
    pin1.isKnocked = true
    const transferSpeed =
      Math.sqrt(pin2.vx * pin2.vx + pin2.vy * pin2.vy) *
      PHYSICS_CONSTANTS.COLLISION_DAMPING
    pin1.vx = -collision.normalX * transferSpeed
    pin1.vy = -collision.normalY * transferSpeed
  }
  // Both are knocked - bounce off each other
  else {
    const v1n = pin1.vx * collision.normalX + pin1.vy * collision.normalY
    const v2n = pin2.vx * collision.normalX + pin2.vy * collision.normalY

    // Exchange normal velocities (elastic collision)
    const v1nNew = v2n * PHYSICS_CONSTANTS.COLLISION_DAMPING
    const v2nNew = v1n * PHYSICS_CONSTANTS.COLLISION_DAMPING

    // Update velocities
    pin1.vx += (v1nNew - v1n) * collision.normalX
    pin1.vy += (v1nNew - v1n) * collision.normalY
    pin2.vx += (v2nNew - v2n) * collision.normalX
    pin2.vy += (v2nNew - v2n) * collision.normalY
  }

  // Separate overlapping pins
  const separationX = collision.normalX * collision.overlap * 0.5
  const separationY = collision.normalY * collision.overlap * 0.5

  pin1.x -= separationX
  pin1.y -= separationY
  pin2.x += separationX
  pin2.y += separationY
}

// Update ball position and velocity
function updateBall(ball: Ball): void {
  // Apply velocity
  ball.x += ball.vx
  ball.y += ball.vy

  // Apply friction
  ball.vx *= PHYSICS_CONSTANTS.FRICTION
  ball.vy *= PHYSICS_CONSTANTS.FRICTION

  // Keep ball within lane bounds (bounce off walls)
  if (ball.x - ball.radius < 0) {
    ball.x = ball.radius
    ball.vx = Math.abs(ball.vx) * 0.5 // dampen bounce
  } else if (ball.x + ball.radius > PHYSICS_CONSTANTS.LANE_WIDTH) {
    ball.x = PHYSICS_CONSTANTS.LANE_WIDTH - ball.radius
    ball.vx = -Math.abs(ball.vx) * 0.5 // dampen bounce
  }
}

// Update pin position and velocity
function updatePin(pin: Pin): void {
  if (!pin.isKnocked) return

  // Apply velocity
  pin.x += pin.vx
  pin.y += pin.vy

  // Apply friction
  pin.vx *= PHYSICS_CONSTANTS.PIN_FRICTION
  pin.vy *= PHYSICS_CONSTANTS.PIN_FRICTION

  // Update rotation based on velocity
  pin.rotation += (Math.abs(pin.vx) + Math.abs(pin.vy)) * 5

  // Keep pins within lane bounds (bounce off walls)
  if (pin.x - pin.radius < 0) {
    pin.x = pin.radius
    pin.vx = Math.abs(pin.vx) * 0.5
  } else if (pin.x + pin.radius > PHYSICS_CONSTANTS.LANE_WIDTH) {
    pin.x = PHYSICS_CONSTANTS.LANE_WIDTH - pin.radius
    pin.vx = -Math.abs(pin.vx) * 0.5
  }

  // Pins stop at end of lane
  if (pin.y > PHYSICS_CONSTANTS.LANE_LENGTH) {
    pin.y = PHYSICS_CONSTANTS.LANE_LENGTH
    pin.vy = 0
  }
}

// Physics engine class
export class PhysicsEngine {
  ball: Ball
  pins: Pin[]

  constructor(ball: Ball, pins: Pin[]) {
    this.ball = ball
    this.pins = pins
  }

  // Update physics for one frame
  update(): void {
    // Update ball
    updateBall(this.ball)

    // Check ball-pin collisions
    for (const pin of this.pins) {
      resolveBallPinCollision(this.ball, pin)
    }

    // Update pins and check pin-pin collisions
    for (let i = 0; i < this.pins.length; i++) {
      updatePin(this.pins[i])

      // Check collisions with subsequent pins
      for (let j = i + 1; j < this.pins.length; j++) {
        resolvePinPinCollision(this.pins[i], this.pins[j])
      }
    }
  }

  // Check if ball has stopped moving
  isBallStopped(): boolean {
    const speed = Math.sqrt(this.ball.vx * this.ball.vx + this.ball.vy * this.ball.vy)
    return speed < PHYSICS_CONSTANTS.STOP_THRESHOLD
  }

  // Check if ball has exited the lane
  isBallExited(): boolean {
    return this.ball.y > PHYSICS_CONSTANTS.LANE_LENGTH
  }

  // Check if all pins have settled (no more movement)
  havePinsSettled(): boolean {
    for (const pin of this.pins) {
      if (pin.isKnocked) {
        const speed = Math.sqrt(pin.vx * pin.vx + pin.vy * pin.vy)
        if (speed > PHYSICS_CONSTANTS.STOP_THRESHOLD) {
          return false
        }
      }
    }
    return true
  }

  // Count knocked pins
  countKnockedPins(): number {
    return this.pins.filter((pin) => pin.isKnocked).length
  }

  // Get count of pins still standing
  countStandingPins(): number {
    return this.pins.filter((pin) => !pin.isKnocked).length
  }
}
