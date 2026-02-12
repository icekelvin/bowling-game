# Design: Physics-Based Roll Simulation

## Architecture Overview

The physics simulation is a **client-side only** enhancement. The backend remains unchanged - it receives the final pin count via the existing `/api/games/:id/roll` endpoint. This ensures:
- Scoring integrity (server still validates)
- No backend changes required
- Deterministic results can be verified

## Component Structure

```
frontend/src/components/Game/
├── RollControls.tsx          # Modified: Add power/angle inputs
├── GameBoard.tsx             # Modified: Add simulation view toggle
├── PinDisplay.tsx            # Unchanged (shows final state)
├── SimulationView.tsx        # NEW: Canvas-based lane visualization
├── BallPhysics.ts            # NEW: Physics engine module
└── LaneRenderer.ts           # NEW: Rendering utilities
```

## Physics Engine Design

### Simplified Bowling Physics

We use a **2D top-down approximation** for performance and simplicity:

```
Ball properties:
- Position (x, y) in lane coordinates
- Velocity (vx, vy) from power + angle
- Radius: 10px (scaled)
- Mass: constant

Pin properties:
- Position (x, y) in triangle formation
- Radius: 8px (scaled)
- Mass: constant
- State: standing / knocked

Lane dimensions (scaled):
- Width: 200 units
- Length: 600 units
- Pin deck starts at y = 500
```

### Physics Steps per Frame

1. **Apply ball velocity**: `position += velocity * dt`
2. **Apply friction**: `velocity *= friction_coefficient` (0.98 per frame)
3. **Check ball-pin collisions**: Distance < (ball_radius + pin_radius)
4. **Resolve collision**: Transfer momentum to pin, mark pin as "knocked"
5. **Check pin-pin collisions**: Knocked pins can knock other pins
6. **Stop condition**: Ball stops (velocity < threshold) or exits lane

### Input-to-Physics Mapping

```
Power (0-100) -> Initial velocity y component
  0%  = 0 px/frame
  100% = 15 px/frame

Angle (-15° to +15°) -> Initial velocity x component
  -15° = ball curves left
   0°  = straight down center
  +15° = ball curves right
```

## State Machine

```
[SETUP] -> [AIMING] -> [ROLLING] -> [RESOLVING] -> [COMPLETE]
   ^                                              |
   |______________________________________________|
```

- **SETUP**: Initialize pins in triangle formation
- **AIMING**: Player adjusts power and angle sliders
- **ROLLING**: Ball moves, physics updates each frame
- **RESOLVING**: Wait for all pins to settle
- **COMPLETE**: Count knocked pins, call `onRoll(pins_knocked)`

## Performance Considerations

- Target: 60 FPS using `requestAnimationFrame`
- Physics runs at 60 Hz with fixed timestep
- Canvas rendering with 2D context (no WebGL needed)
- Early termination when ball stops moving
- Maximum 3 second timeout for any roll

## Mobile Considerations

- Touch-friendly sliders for power/angle
- Canvas scales with container width
- Prevent scroll during roll animation
- Tap-to-roll after setting parameters

## Error Handling

- Physics timeout: Count pins knocked so far
- Ball stuck: Detect zero velocity, end roll
- State desync: Reset to AIMING on error
