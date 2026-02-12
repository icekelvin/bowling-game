# Proposal: Add Physics-Based Roll Simulation

## Summary
Replace the current button-based roll input with an interactive physics simulation where players adjust power and angle to roll the ball down the lane, with visual ball movement and pin collision physics.

## Motivation
The current number-button input lacks immersion and game-like feel. A physics simulation adds:
- **Engagement**: Skill-based controls make rolling feel like actual bowling
- **Visual feedback**: Players see the ball travel and pins fall in real-time
- **Replayability**: Subtle physics variations create unique roll outcomes
- **Accessibility**: More intuitive than mentally calculating pin counts

## Scope

### In Scope
- Power slider control (0-100% power)
- Angle adjustment control (-15° to +15° from center)
- 2D top-down lane visualization with animated ball
- Basic physics: ball velocity, lane friction, pin collision detection
- Pin scatter animation when hit by ball
- Integration with existing game state and scoring

### Out of Scope
- 3D graphics (WebGL/Three.js)
- Advanced spin/curve physics
- Networked multiplayer synchronization
- Sound effects (can be added later)
- Replay system

## Change ID
`add-physics-based-roll-simulation`

## Affected Capabilities
- `game/roll-controls` - Replaces button input with physics simulation
- `game/visualization` - Adds lane and ball animation display
- `game/physics` - New capability for ball/pin simulation

## Related Requirements
None (this is a new feature set)

## Success Criteria
1. Players can set power and angle before each roll
2. Ball animates down lane with trajectory based on inputs
3. Pins fall based on collision with ball and each other
4. Final pin count is calculated and sent to backend
5. Simulation completes within 3 seconds maximum
6. Works on mobile and desktop browsers
