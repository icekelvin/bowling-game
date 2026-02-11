# Spec: Game Core

## Capability Overview
`game-core` provides the fundamental bowling game logic including score calculation, frame management, and game state transitions for standard 10-pin bowling.

## ADDED Requirements

### Requirement: Frame Structure
The system must represent a standard 10-frame bowling game where each frame consists of up to 2 rolls (except the 10th frame which may have 3).

#### Scenario: Standard frame has two rolls
- Given the game is in frames 1-9
- When a player completes a frame without a strike or spare
- Then the frame contains exactly 2 rolls
- And the sum of rolls is less than 10

#### Scenario: Tenth frame can have three rolls
- Given the game is in frame 10
- When the player rolls a strike or spare
- Then the player receives bonus rolls (up to 3 total)
- And the frame score includes all bonus rolls

### Requirement: Strike Detection and Scoring
The system must recognize strikes (all 10 pins knocked down on the first roll) and calculate their bonus correctly.

#### Scenario: Strike scores 10 plus next two rolls
- Given a player rolls a strike in frame 1
- And the player rolls 3 and 4 in frame 2
- When the frame 1 score is calculated
- Then the score equals 17 (10 + 3 + 4)

#### Scenario: Consecutive strikes accumulate bonuses
- Given a player rolls strikes in frames 1, 2, and 3
- When the scores are calculated
- Then frame 1 score equals 30 (10 + 10 + 10)
- And frame 2 score equals 20 (10 + 10 + next roll)

#### Scenario: Tenth frame strike allows bonus rolls
- Given the game is in frame 10
- When the player rolls a strike on the first roll
- Then the player receives two additional rolls
- And those rolls count as bonus for the strike

### Requirement: Spare Detection and Scoring
The system must recognize spares (all 10 pins knocked down using both rolls) and calculate their bonus correctly.

#### Scenario: Spare scores 10 plus next roll
- Given a player rolls a spare in frame 1 (rolls 6 and 4)
- And the player rolls 5 on the first roll of frame 2
- When the frame 1 score is calculated
- Then the score equals 15 (10 + 5)

#### Scenario: Spare requires exactly 10 pins across two rolls
- Given a player's first roll knocks down 7 pins
- When the second roll knocks down 3 pins
- Then the frame is marked as a spare
- And no individual roll equals 10

### Requirement: Open Frame Scoring
The system must correctly score frames that are neither strikes nor spares.

#### Scenario: Open frame scores sum of rolls
- Given a player rolls 4 and 3 in a frame
- And neither roll equals 10
- And the sum of rolls is less than 10
- When the frame score is calculated
- Then the score equals 7

### Requirement: Roll Validation
The system must validate each roll to ensure it follows bowling rules.

#### Scenario: Roll cannot exceed standing pins
- Given a frame starts with 10 pins
- And the first roll knocks down 6 pins
- When the player attempts to record a second roll of 5 pins
- Then the system rejects the roll as invalid
- And returns an error indicating the roll exceeds available pins

#### Scenario: Roll must be between 0 and 10
- Given a player attempts to record a roll
- When the roll value is less than 0 or greater than 10
- Then the system rejects the roll as invalid

#### Scenario: Cannot roll after game completion
- Given a game has been completed (all 10 frames finished)
- When a player attempts to record an additional roll
- Then the system rejects the roll
- And returns an error indicating the game is complete

### Requirement: Game Completion Detection
The system must determine when a game is complete based on the 10th frame rolls.

#### Scenario: Game ends after two rolls in tenth frame (open)
- Given the game is in frame 10
- When the player completes two rolls without a strike or spare
- Then the game is marked as complete
- And no further rolls are allowed

#### Scenario: Game ends after two bonus rolls in tenth frame (strike)
- Given the game is in frame 10
- And the player rolls a strike on the first roll
- When the player completes two bonus rolls
- Then the game is marked as complete

#### Scenario: Game ends after one bonus roll in tenth frame (spare)
- Given the game is in frame 10
- And the player rolls a spare (using 2 rolls)
- When the player completes the bonus roll
- Then the game is marked as complete

### Requirement: Maximum Score
The system must enforce and validate the maximum possible score of 300.

#### Scenario: Perfect game achieves score of 300
- Given a player rolls a strike in every frame (12 strikes total)
- When all frames are scored
- Then the final score equals 300

#### Scenario: No score can exceed 300
- Given any valid sequence of rolls
- When the game is complete
- Then the final score is less than or equal to 300

### Requirement: Progressive Score Calculation
The system must calculate running scores that include bonus points from subsequent rolls.

#### Scenario: Strike score is pending until bonuses are known
- Given a player rolls a strike in frame 10
- When the frame score is calculated before bonus rolls
- Then the frame score is marked as pending
- And the score is updated after bonus rolls are recorded

#### Scenario: Running score includes all completed frames
- Given frames 1-5 are completed with known scores
- And frame 6 has a strike with pending bonus
- When the running total is displayed
- Then the total includes scores for frames 1-5
- And excludes the pending frame 6

### Requirement: Game State Tracking
The system must maintain the current state of an in-progress game.

#### Scenario: Track current frame and roll
- Given a new game is started
- When the player records rolls
- Then the system tracks the current frame number (1-10)
- And the system tracks the current roll number within the frame

#### Scenario: Game state persists all recorded rolls
- Given a game has multiple frames completed
- When the game state is retrieved
- Then all previously recorded rolls are present
- And each roll is associated with its frame and roll number

## Cross-References
- Depends on: `game-persistence` for storing game state
- Used by: `api-layer` for game operations
- Used by: `frontend-game-ui` for game display
