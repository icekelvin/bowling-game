# Tasks: Add Physics-Based Roll Simulation

## Phase 1: Core Physics Engine

### 1.1 Create Physics Types and Constants
- [x] Define ball and pin interfaces in `frontend/src/types/physics.ts`
- [x] Define lane dimensions and constants
- **Verify**: TypeScript compiles without errors

### 1.2 Implement Ball Physics
- [x] Create `frontend/src/components/Game/BallPhysics.ts`
- [x] Implement ball movement with velocity and friction
- [x] Implement ball-pin collision detection (circle-circle)
- [x] Implement pin-pin collision for chain reactions
- **Verify**: Unit tests pass for physics calculations

### 1.3 Create Lane Renderer
- [x] Create `frontend/src/components/Game/LaneRenderer.ts`
- [x] Implement canvas drawing for lane, ball, and pins
- [x] Implement pin scatter animation (position + rotation change on hit)
- **Verify**: Manual visual check in browser

## Phase 2: Simulation View Component

### 2.1 Create SimulationView Component
- [x] Create `frontend/src/components/Game/SimulationView.tsx`
- [x] Integrate BallPhysics with canvas animation loop
- [x] Implement state machine: SETUP → AIMING → ROLLING → RESOLVING → COMPLETE
- [x] Hook up to existing `onRoll` callback with final pin count
- **Verify**: Component renders lane, ball, and pins

### 2.2 Add Power and Angle Controls
- [x] Add power slider (0-100%) to RollControls or new control panel
- [x] Add angle slider (-15° to +15°)
- [x] Display current values visually
- **Verify**: Sliders update and display values correctly

### 2.3 Implement Roll Animation
- [x] Wire up "Roll" button to start physics simulation
- [x] Ball animates from top to bottom of lane
- [x] Pins animate when hit by ball
- [x] Animation completes with pin count
- **Verify**: End-to-end roll works, pins knocked calculated correctly

## Phase 3: Integration

### 3.1 Replace Button Controls with Simulation
- [x] Modify GameBoard.tsx to show SimulationView instead of RollControls
- [x] Pass game state (pins standing) to simulation
- [x] Handle roll completion → update game state
- **Verify**: Playing a full game works with simulation

### 3.2 Handle 10th Frame Edge Cases
- [x] 10th frame requires up to 3 rolls
- [x] Reset ball position between rolls
- [x] Keep knocked pins down within same frame
- [x] Reset all pins for spare/strike continuation
- **Verify**: 10th frame scoring is correct after simulation

### 3.3 Mobile Responsiveness
- [x] Ensure canvas scales properly on mobile
- [x] Touch-friendly controls (larger hit targets)
- [x] Test on mobile viewport sizes
- **Verify**: Works on 375px width viewport

## Phase 4: Polish

### 4.1 Add Roll Result Feedback
- [x] Show "Knocked X pins!" message after roll
- [x] Highlight strike/spare achievements
- [x] Smooth transition back to score sheet
- **Verify**: Visual feedback appears after each roll

### 4.2 Performance Optimization
- [x] Profile animation frame rate
- [x] Optimize physics calculations if < 60 FPS
- [x] Add early termination when ball stops
- **Verify**: Maintains 60 FPS on mid-range mobile device

## Dependencies
- Task 1.1 blocks 1.2, 1.3
- Tasks 1.x block 2.x
- Tasks 2.x block 3.x
- Task 3.1 blocks 3.2
- Tasks 3.x block 4.x

## Parallelizable Work
- 1.2 and 1.3 can run in parallel after 1.1
- 4.1 and 4.2 can run in parallel
