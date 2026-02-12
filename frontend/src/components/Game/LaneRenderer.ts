import { Ball, Pin, PHYSICS_CONSTANTS } from '@/types/physics'

// Colors for rendering
const COLORS = {
  lane: '#d4a574', // wood color
  laneBorder: '#8b6914',
  gutter: '#333333',
  foulLine: '#ffffff',
  arrow: '#ffffff',
  ball: '#1a1a1a',
  pin: '#ffffff',
  pinKnocked: '#999999',
  pinNumber: '#cc0000',
  pinNumberKnocked: '#666666',
} as const

// Scale factor for rendering (will be calculated based on canvas size)
interface ScaleFactors {
  scaleX: number
  scaleY: number
  offsetX: number
  offsetY: number
}

// Calculate scale factors to fit lane in canvas
function calculateScale(
  canvasWidth: number,
  canvasHeight: number
): ScaleFactors {
  const padding = 10
  const availableWidth = canvasWidth - padding * 2
  const availableHeight = canvasHeight - padding * 2

  const scaleX = availableWidth / PHYSICS_CONSTANTS.LANE_WIDTH
  const scaleY = availableHeight / PHYSICS_CONSTANTS.LANE_LENGTH

  // Use uniform scaling to maintain aspect ratio
  const scale = Math.min(scaleX, scaleY)

  // Center the lane
  const renderWidth = PHYSICS_CONSTANTS.LANE_WIDTH * scale
  const renderHeight = PHYSICS_CONSTANTS.LANE_LENGTH * scale
  const offsetX = (canvasWidth - renderWidth) / 2
  const offsetY = (canvasHeight - renderHeight) / 2

  return { scaleX: scale, scaleY: scale, offsetX, offsetY }
}

// Transform physics coordinates to canvas coordinates
function toCanvas(
  x: number,
  y: number,
  scale: ScaleFactors
): { x: number; y: number } {
  return {
    x: scale.offsetX + x * scale.scaleX,
    y: scale.offsetY + y * scale.scaleY,
  }
}

// Draw the lane background
function drawLane(ctx: CanvasRenderingContext2D, scale: ScaleFactors): void {
  const topLeft = toCanvas(0, 0, scale)
  const bottomRight = toCanvas(
    PHYSICS_CONSTANTS.LANE_WIDTH,
    PHYSICS_CONSTANTS.LANE_LENGTH,
    scale
  )

  const width = bottomRight.x - topLeft.x
  const height = bottomRight.y - topLeft.y

  // Draw lane surface
  ctx.fillStyle = COLORS.lane
  ctx.fillRect(topLeft.x, topLeft.y, width, height)

  // Draw lane border
  ctx.strokeStyle = COLORS.laneBorder
  ctx.lineWidth = 2
  ctx.strokeRect(topLeft.x, topLeft.y, width, height)

  // Draw gutters (darker strips on sides)
  const gutterWidth = 15 * scale.scaleX
  ctx.fillStyle = COLORS.gutter
  ctx.fillRect(topLeft.x, topLeft.y, gutterWidth, height)
  ctx.fillRect(bottomRight.x - gutterWidth, topLeft.y, gutterWidth, height)

  // Draw foul line at top
  const foulLineY = toCanvas(0, 40, scale).y
  ctx.strokeStyle = COLORS.foulLine
  ctx.lineWidth = 3
  ctx.beginPath()
  ctx.moveTo(topLeft.x, foulLineY)
  ctx.lineTo(bottomRight.x, foulLineY)
  ctx.stroke()

  // Draw target arrows (small triangles)
  const arrowY = toCanvas(0, 150, scale).y
  const centerX = (topLeft.x + bottomRight.x) / 2
  const arrowSpacing = 20 * scale.scaleX

  ctx.fillStyle = COLORS.arrow
  for (let i = -2; i <= 2; i++) {
    const arrowX = centerX + i * arrowSpacing
    ctx.beginPath()
    ctx.moveTo(arrowX, arrowY - 8 * scale.scaleY)
    ctx.lineTo(arrowX - 6 * scale.scaleX, arrowY + 4 * scale.scaleY)
    ctx.lineTo(arrowX + 6 * scale.scaleX, arrowY + 4 * scale.scaleY)
    ctx.closePath()
    ctx.fill()
  }
}

// Draw the ball
function drawBall(
  ctx: CanvasRenderingContext2D,
  ball: Ball,
  scale: ScaleFactors
): void {
  const pos = toCanvas(ball.x, ball.y, scale)
  const radius = ball.radius * scale.scaleX

  // Ball body
  ctx.fillStyle = COLORS.ball
  ctx.beginPath()
  ctx.arc(pos.x, pos.y, radius, 0, Math.PI * 2)
  ctx.fill()

  // Ball highlight (3D effect)
  ctx.fillStyle = 'rgba(255, 255, 255, 0.2)'
  ctx.beginPath()
  ctx.arc(pos.x - radius * 0.3, pos.y - radius * 0.3, radius * 0.4, 0, Math.PI * 2)
  ctx.fill()

  // Ball outline
  ctx.strokeStyle = '#000000'
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.arc(pos.x, pos.y, radius, 0, Math.PI * 2)
  ctx.stroke()
}

// Draw a single pin
function drawPin(
  ctx: CanvasRenderingContext2D,
  pin: Pin,
  scale: ScaleFactors
): void {
  const pos = toCanvas(pin.x, pin.y, scale)
  const radius = pin.radius * scale.scaleX

  // Pin body (circle for simplicity in 2D top-down)
  ctx.fillStyle = pin.isKnocked ? COLORS.pinKnocked : COLORS.pin
  ctx.beginPath()
  ctx.arc(pos.x, pos.y, radius, 0, Math.PI * 2)
  ctx.fill()

  // Pin outline
  ctx.strokeStyle = pin.isKnocked ? '#555555' : '#888888'
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.arc(pos.x, pos.y, radius, 0, Math.PI * 2)
  ctx.stroke()

  // Pin number
  ctx.fillStyle = pin.isKnocked ? COLORS.pinNumberKnocked : COLORS.pinNumber
  ctx.font = `bold ${Math.max(8, radius)}px Arial`
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'

  // If knocked, rotate the number slightly for visual effect
  ctx.save()
  ctx.translate(pos.x, pos.y)
  if (pin.isKnocked) {
    ctx.rotate((pin.rotation * Math.PI) / 180)
  }
  ctx.fillText(pin.id.toString(), 0, 0)
  ctx.restore()

  // If knocked, draw a small indicator
  if (pin.isKnocked) {
    ctx.fillStyle = 'rgba(0, 0, 0, 0.3)'
    ctx.beginPath()
    ctx.arc(pos.x + 2, pos.y + 2, radius * 0.8, 0, Math.PI * 2)
    ctx.fill()
  }
}

// Draw all pins
function drawPins(
  ctx: CanvasRenderingContext2D,
  pins: Pin[],
  scale: ScaleFactors
): void {
  // Draw standing pins first, then knocked pins on top
  const standingPins = pins.filter((p) => !p.isKnocked)
  const knockedPins = pins.filter((p) => p.isKnocked)

  for (const pin of standingPins) {
    drawPin(ctx, pin, scale)
  }
  for (const pin of knockedPins) {
    drawPin(ctx, pin, scale)
  }
}

// Draw aiming guide (shows predicted trajectory)
function drawAimingGuide(
  ctx: CanvasRenderingContext2D,
  ball: Ball,
  power: number,
  angle: number,
  scale: ScaleFactors
): void {
  if (power === 0) return

  const startPos = toCanvas(ball.x, ball.y, scale)

  // Calculate predicted trajectory
  const angleRad = (angle * Math.PI) / 180
  const speed = (power / 100) * PHYSICS_CONSTANTS.BALL_MAX_VELOCITY
  const vx = speed * Math.sin(angleRad)
  const vy = speed * Math.cos(angleRad)

  // Draw trajectory line
  ctx.strokeStyle = 'rgba(255, 255, 255, 0.5)'
  ctx.lineWidth = 2
  ctx.setLineDash([5, 5])
  ctx.beginPath()
  ctx.moveTo(startPos.x, startPos.y)

  // Simulate trajectory for a short distance
  let simX = ball.x
  let simY = ball.y
  let simVx = vx
  let simVy = vy

  for (let i = 0; i < 30; i++) {
    simX += simVx
    simY += simVy
    simVx *= PHYSICS_CONSTANTS.FRICTION
    simVy *= PHYSICS_CONSTANTS.FRICTION

    const pos = toCanvas(simX, simY, scale)
    ctx.lineTo(pos.x, pos.y)
  }

  ctx.stroke()
  ctx.setLineDash([])

  // Draw angle indicator
  ctx.strokeStyle = 'rgba(255, 255, 0, 0.7)'
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.moveTo(startPos.x, startPos.y)

  const indicatorLength = 40 * scale.scaleX
  const endX = startPos.x + Math.sin(angleRad) * indicatorLength
  const endY = startPos.y + Math.cos(angleRad) * indicatorLength

  ctx.lineTo(endX, endY)
  ctx.stroke()
}

// Main render function
export function renderLane(
  ctx: CanvasRenderingContext2D,
  canvasWidth: number,
  canvasHeight: number,
  ball: Ball,
  pins: Pin[],
  showAimingGuide: boolean,
  power?: number,
  angle?: number
): void {
  // Clear canvas
  ctx.clearRect(0, 0, canvasWidth, canvasHeight)

  // Calculate scale
  const scale = calculateScale(canvasWidth, canvasHeight)

  // Draw lane
  drawLane(ctx, scale)

  // Draw aiming guide if enabled
  if (showAimingGuide && power !== undefined && angle !== undefined) {
    drawAimingGuide(ctx, ball, power, angle, scale)
  }

  // Draw pins
  drawPins(ctx, pins, scale)

  // Draw ball (on top of pins for depth)
  drawBall(ctx, ball, scale)
}

// Export scale calculation for external use (e.g., hit testing)
export { calculateScale, toCanvas }
